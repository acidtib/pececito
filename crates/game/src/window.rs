use std::sync::mpsc::Sender;

use x11rb::connection::Connection;
use x11rb::errors::ReplyError;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ConnectionExt, EventMask, GetPropertyReply, MapState,
    Window,
};
use x11rb::rust_connection::RustConnection;

use crate::{GameProcess, GameWindow, Rect};

/// Keeps one X11 connection and interned atoms for repeated game window scans.
pub(crate) struct WindowScanner {
    connection: RustConnection,
    root: Window,
    atoms: Atoms,
}

impl WindowScanner {
    pub(crate) fn new() -> Result<Self, String> {
        let (connection, root) = connect()?;
        let atoms = Atoms::intern(&connection)?;
        Ok(WindowScanner {
            connection,
            root,
            atoms,
        })
    }

    pub(crate) fn connection(&self) -> &RustConnection {
        &self.connection
    }

    /// Proton runs the client under XWayland, so the window is found through EWMH: the top-level
    /// whose `_NET_WM_PID` is the client's pid.
    pub(crate) fn find_window(&self, process: &GameProcess) -> Result<Option<GameWindow>, String> {
        let clients = get_property(
            &self.connection,
            self.root,
            self.atoms.client_list,
            AtomEnum::WINDOW.into(),
            u32::MAX,
        )?;
        for window in clients.value32().into_iter().flatten() {
            let Some(pid_reply) = get_property_if_present(
                &self.connection,
                window,
                self.atoms.wm_pid,
                AtomEnum::CARDINAL.into(),
                1,
            )?
            else {
                continue;
            };
            let window_pid = pid_reply.value32().and_then(|mut values| values.next());
            if window_pid != Some(process.pid) {
                continue;
            }
            let Some(title) = get_property_if_present(
                &self.connection,
                window,
                self.atoms.wm_name,
                self.atoms.utf8_string,
                u32::MAX,
            )?
            else {
                continue;
            };
            let Some(class) = get_property_if_present(
                &self.connection,
                window,
                AtomEnum::WM_CLASS.into(),
                AtomEnum::STRING.into(),
                u32::MAX,
            )?
            else {
                continue;
            };
            let Some(geometry) = root_geometry_if_present(&self.connection, self.root, window)?
            else {
                continue;
            };
            return Ok(Some(GameWindow {
                process: process.clone(),
                window_id: window,
                title: String::from_utf8_lossy(&title.value).into_owned(),
                class: wm_class_name(&class.value),
                geometry,
            }));
        }
        Ok(None)
    }
}

/// Checks whether a window has keyboard focus, keeping one X connection for repeated checks.
pub struct FocusReader {
    connection: RustConnection,
    root: Window,
    active_window: u32,
    window: Window,
}

impl FocusReader {
    pub fn new(window: &GameWindow) -> Result<Self, String> {
        let (connection, root) = connect()?;
        let active_window = Atoms::intern(&connection)?.active_window;
        Ok(FocusReader {
            connection,
            root,
            active_window,
            window: window.window_id,
        })
    }

    /// The X11 window with keyboard focus. While a native Wayland window has focus, XWayland
    /// reports none.
    pub fn active_window(&self) -> Result<Option<u32>, String> {
        let active = get_property(
            &self.connection,
            self.root,
            self.active_window,
            AtomEnum::WINDOW.into(),
            1,
        )?
        .value32()
        .and_then(|mut values| values.next());
        Ok(active.filter(|window| *window != 0))
    }

    /// Whether keystrokes go to the window now.
    pub fn has_focus(&self) -> Result<bool, String> {
        Ok(self.active_window()? == Some(self.window))
    }
}

/// Whether an X server accepts connections at `DISPLAY`.
pub fn x11_reachable() -> bool {
    connect().is_ok()
}

/// Sends where a window's frame sits, from its content's position and `_NET_FRAME_EXTENTS`,
/// each time the window moves or its frame changes, until the window goes or the receiver is
/// dropped. Toolkits look for a parent frame window, which KWin doesn't make. Unmapping freezes
/// the position: on close the window manager drops the frame and moves the window back.
pub fn follow_frame(window: u32, positions: Sender<(i32, i32)>) -> Result<(), String> {
    let (connection, root) = connect()?;
    let extents_atom = connection
        .intern_atom(false, b"_NET_FRAME_EXTENTS")
        .map_err(|error| format!("_NET_FRAME_EXTENTS: {error}"))?
        .reply()
        .map_err(|error| format!("_NET_FRAME_EXTENTS: {error}"))?
        .atom;
    let events = EventMask::STRUCTURE_NOTIFY | EventMask::PROPERTY_CHANGE;
    connection
        .change_window_attributes(window, &ChangeWindowAttributesAux::new().event_mask(events))
        .map_err(|error| format!("watching window {window:#x}: {error}"))?
        .check()
        .map_err(|error| format!("watching window {window:#x}: {error}"))?;
    let mut mapped = connection
        .get_window_attributes(window)
        .map_err(|error| format!("state of window {window:#x}: {error}"))?
        .reply()
        .map_err(|error| format!("state of window {window:#x}: {error}"))?
        .map_state
        == MapState::VIEWABLE;
    let mut last = None;
    let mut check = mapped;
    let handle = |event: Event, mapped: &mut bool, check: &mut bool| -> bool {
        match event {
            Event::MapNotify(_) => {
                *mapped = true;
                *check = true;
                true
            }
            Event::UnmapNotify(_) => {
                *mapped = false;
                true
            }
            Event::ConfigureNotify(_) => {
                *check = true;
                true
            }
            Event::PropertyNotify(property) if property.atom == extents_atom => {
                *check = true;
                true
            }
            Event::DestroyNotify(_) => false,
            _ => true,
        }
    };
    loop {
        if check && mapped {
            let frame = frame_position(&connection, root, window, extents_atom)?;
            if last != Some(frame) {
                if positions.send(frame).is_err() {
                    return Ok(());
                }
                last = Some(frame);
            }
        }
        check = false;
        let event = connection
            .wait_for_event()
            .map_err(|error| format!("events of window {window:#x}: {error}"))?;
        if !handle(event, &mut mapped, &mut check) {
            return Ok(());
        }
        while let Some(event) = connection
            .poll_for_event()
            .map_err(|error| format!("events of window {window:#x}: {error}"))?
        {
            if !handle(event, &mut mapped, &mut check) {
                return Ok(());
            }
        }
    }
}

fn frame_position(
    connection: &RustConnection,
    root: Window,
    window: Window,
    extents_atom: u32,
) -> Result<(i32, i32), String> {
    let content = root_geometry(connection, root, window)?;
    let extents = get_property(
        connection,
        window,
        extents_atom,
        AtomEnum::CARDINAL.into(),
        4,
    )?;
    let extents: Vec<u32> = extents.value32().into_iter().flatten().collect();
    let (left, top) = match extents.as_slice() {
        &[left, _right, top, _bottom] => (
            i32::try_from(left).unwrap_or(0),
            i32::try_from(top).unwrap_or(0),
        ),
        _ => (0, 0),
    };
    Ok((content.x - left, content.y - top))
}

fn connect() -> Result<(RustConnection, Window), String> {
    let (connection, screen_number) =
        x11rb::connect(None).map_err(|error| format!("connecting to the X server: {error}"))?;
    let root = connection
        .setup()
        .roots
        .get(screen_number)
        .ok_or_else(|| format!("X screen {screen_number} does not exist"))?
        .root;
    Ok((connection, root))
}

struct Atoms {
    active_window: u32,
    client_list: u32,
    wm_pid: u32,
    wm_name: u32,
    utf8_string: u32,
}

impl Atoms {
    fn intern(connection: &RustConnection) -> Result<Self, String> {
        let send = |name: &str| {
            connection
                .intern_atom(false, name.as_bytes())
                .map_err(|error| format!("{name}: {error}"))
        };
        let active_window = send("_NET_ACTIVE_WINDOW")?;
        let client_list = send("_NET_CLIENT_LIST")?;
        let wm_pid = send("_NET_WM_PID")?;
        let wm_name = send("_NET_WM_NAME")?;
        let utf8_string = send("UTF8_STRING")?;
        Ok(Atoms {
            active_window: active_window
                .reply()
                .map_err(|error| format!("_NET_ACTIVE_WINDOW: {error}"))?
                .atom,
            client_list: client_list
                .reply()
                .map_err(|error| format!("_NET_CLIENT_LIST: {error}"))?
                .atom,
            wm_pid: wm_pid
                .reply()
                .map_err(|error| format!("_NET_WM_PID: {error}"))?
                .atom,
            wm_name: wm_name
                .reply()
                .map_err(|error| format!("_NET_WM_NAME: {error}"))?
                .atom,
            utf8_string: utf8_string
                .reply()
                .map_err(|error| format!("UTF8_STRING: {error}"))?
                .atom,
        })
    }
}

fn get_property(
    connection: &RustConnection,
    window: Window,
    property: u32,
    kind: u32,
    length: u32,
) -> Result<GetPropertyReply, String> {
    connection
        .get_property(false, window, property, kind, 0, length)
        .map_err(|error| format!("reading property of window {window:#x}: {error}"))?
        .reply()
        .map_err(|error| format!("reading property of window {window:#x}: {error}"))
}

/// Returns `Ok(None)` when the window closed before the X server answered.
fn get_property_if_present(
    connection: &RustConnection,
    window: Window,
    property: u32,
    kind: u32,
    length: u32,
) -> Result<Option<GetPropertyReply>, String> {
    let failed =
        |error: &dyn std::fmt::Display| format!("reading property of window {window:#x}: {error}");
    match connection
        .get_property(false, window, property, kind, 0, length)
        .map_err(|error| failed(&error))?
        .reply()
    {
        Ok(reply) => Ok(Some(reply)),
        Err(ReplyError::X11Error(_)) => Ok(None),
        Err(error) => Err(failed(&error)),
    }
}

fn root_geometry(
    connection: &RustConnection,
    root: Window,
    window: Window,
) -> Result<Rect, String> {
    let geometry_cookie = connection
        .get_geometry(window)
        .map_err(|error| format!("geometry of window {window:#x}: {error}"))?;
    let origin_cookie = connection
        .translate_coordinates(window, root, 0, 0)
        .map_err(|error| format!("position of window {window:#x}: {error}"))?;
    let geometry = geometry_cookie
        .reply()
        .map_err(|error| format!("geometry of window {window:#x}: {error}"))?;
    let origin = origin_cookie
        .reply()
        .map_err(|error| format!("position of window {window:#x}: {error}"))?;
    Ok(Rect {
        x: origin.dst_x.into(),
        y: origin.dst_y.into(),
        width: geometry.width.into(),
        height: geometry.height.into(),
    })
}

/// Returns `Ok(None)` when the window closed before the X server answered.
fn root_geometry_if_present(
    connection: &RustConnection,
    root: Window,
    window: Window,
) -> Result<Option<Rect>, String> {
    let geometry_cookie = connection
        .get_geometry(window)
        .map_err(|error| format!("geometry of window {window:#x}: {error}"))?;
    let origin_cookie = connection
        .translate_coordinates(window, root, 0, 0)
        .map_err(|error| format!("position of window {window:#x}: {error}"))?;
    let geometry = match geometry_cookie.reply() {
        Ok(reply) => reply,
        Err(ReplyError::X11Error(_)) => return Ok(None),
        Err(error) => return Err(format!("geometry of window {window:#x}: {error}")),
    };
    let origin = match origin_cookie.reply() {
        Ok(reply) => reply,
        Err(ReplyError::X11Error(_)) => return Ok(None),
        Err(error) => return Err(format!("position of window {window:#x}: {error}")),
    };
    Ok(Some(Rect {
        x: origin.dst_x.into(),
        y: origin.dst_y.into(),
        width: geometry.width.into(),
        height: geometry.height.into(),
    }))
}

/// `WM_CLASS` is two NUL-terminated strings, instance then class; the class is the stable one.
fn wm_class_name(value: &[u8]) -> String {
    value
        .split(|byte| *byte == 0)
        .rfind(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_class_half_of_wm_class() {
        assert_eq!(wm_class_name(b"steam_app_1\0steam_app_1\0"), "steam_app_1");
        assert_eq!(wm_class_name(b""), "");
    }
}
