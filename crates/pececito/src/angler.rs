use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fishing::{Activity, CAST_LENGTH, HookDelay, Level, Loot, Phase, Run};
use game::{FocusReader, GameAudio, GameWindow, Keyboard, Keystroke, PlayerState, SignalReader};

/// The longest the loop goes without a tick when the game sends no sound.
const TICK: Duration = Duration::from_millis(50);
/// How often focus is checked while no key is due, so the UI can ask for it early.
const FOCUS_CHECK: Duration = Duration::from_secs(1);
/// How often the addon's squares are read.
const SIGNAL_CHECK: Duration = Duration::from_millis(100);
/// How long the addon's squares may be gone, as during a loading screen, before fishing stops.
const SIGNAL_GRACE: Duration = Duration::from_secs(2);
/// After a press to reel in, how long the cast may keep going before the key is pressed again.
const REEL_RETRY: Duration = Duration::from_secs(2);

#[derive(Debug)]
pub enum Report {
    Run(Run),
    /// The names of items the addon has seen looted, by item id.
    ItemNames(HashMap<u32, String>),
    /// Whether the game window has focus, which the loop needs to press keys.
    Focus(bool),
    /// The Pececito addon isn't showing in the game, so fishing stopped.
    AddonMissing,
    Failed(String),
}

#[derive(Debug, PartialEq, Eq)]
enum Command {
    /// Pick up again after a pause.
    Resume,
    /// Reel in the line if one is out, then stop.
    ReelIn,
}

/// Cancels a background reel-in when dropped, so a new session never races an old one.
pub struct ReelGuard {
    cancel: Arc<AtomicBool>,
}

impl Drop for ReelGuard {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// Reeling in at the end of a session.
struct Reeling {
    since: Instant,
    pressed: Option<Instant>,
}

/// Fishes on its own thread: listens to the game and presses the fishing key until dropped or
/// `reel_in` is called. The thread stops within a tick and cleans up after itself, so neither
/// waits for it.
pub struct Angler {
    /// Dropping it is also what tells the thread to stop.
    commands: Sender<Command>,
    reports: Receiver<Report>,
    cancel_reeling: Arc<AtomicBool>,
}

impl Angler {
    /// `wake` runs on the angler's thread after each report, so the caller can drain them.
    pub fn start(
        window: GameWindow,
        keystroke: Keystroke,
        hook_delay: HookDelay,
        wake: impl Fn() + Send + 'static,
    ) -> Self {
        let (commands, command_receiver) = mpsc::channel();
        let (sender, reports) = mpsc::channel();
        let cancel_reeling = Arc::new(AtomicBool::new(false));
        let cancel = Arc::clone(&cancel_reeling);
        thread::spawn(move || {
            let report = |report| {
                if sender.send(report).is_ok() {
                    wake();
                }
            };
            let fishing = Fishing {
                window: &window,
                keystroke: &keystroke,
                commands: &command_receiver,
                cancel_reeling: &cancel,
            };
            if let Err(error) = fishing.fish(hook_delay, &report) {
                report(Report::Failed(error));
            }
        });
        Angler {
            commands,
            reports,
            cancel_reeling,
        }
    }

    pub fn resume(&self) {
        if self.commands.send(Command::Resume).is_err() {
            eprintln!("pececito: can't resume, the fishing thread already ended");
        }
    }

    /// Stops fishing, reeling in first if a line is out or a cast is starting.
    pub fn reel_in(self) -> ReelGuard {
        if self.commands.send(Command::ReelIn).is_err() {
            eprintln!("pececito: can't reel in, the fishing thread already ended");
        }
        ReelGuard {
            cancel: self.cancel_reeling,
        }
    }

    /// The reports that arrived since the last call, oldest first.
    pub fn drain(&self) -> Vec<Report> {
        self.reports.try_iter().collect()
    }
}

struct Fishing<'a> {
    window: &'a GameWindow,
    keystroke: &'a Keystroke,
    commands: &'a Receiver<Command>,
    cancel_reeling: &'a AtomicBool,
}

impl Fishing<'_> {
    fn fish(&self, hook_delay: HookDelay, report: &dyn Fn(Report)) -> Result<(), String> {
        let started = Instant::now();
        let signal = SignalReader::new(self.window)?;
        let focus_reader = FocusReader::new(self.window)?;
        let Some(initial_frame) = signal.read()? else {
            report(Report::AddonMissing);
            return Ok(());
        };
        let initial_focus = focus_reader.has_focus()?;
        report(Report::Focus(initial_focus));
        report(Report::ItemNames(game::item_names(&self.window.process)));
        let mut keyboard = Keyboard::new()?;
        let audio = GameAudio::open(self.window.process.pid)?;
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos() as u64);
        let mut run = Run::new(0.0, hook_delay, seed);
        if initial_focus {
            run.focus_gained(started.elapsed().as_secs_f64());
        }
        report(Report::Run(run.clone()));
        let mut focus: Option<(bool, Instant)> = Some((initial_focus, Instant::now()));
        let mut activity = activity_of(initial_frame.state);
        // A change counts once two reads in a row agree; single reads flicker as the channel ends.
        let mut previous_read = Some(initial_frame);
        let mut moves = Some(initial_frame.moves);
        let mut loot_serial = Some(initial_frame.loot.serial);
        let mut signal_read = Instant::now();
        let mut signal_seen = Instant::now();
        let mut reeling: Option<Reeling> = None;
        loop {
            let chunk = audio.next(TICK)?;
            let now = started.elapsed().as_secs_f64();
            let before = (run.phase, run.history.len());
            let mut looted = false;
            let commands = read_commands(self.commands);
            for command in commands.queued {
                match command {
                    Command::Resume => run.resume(now),
                    Command::ReelIn => {
                        reeling.get_or_insert(Reeling {
                            since: Instant::now(),
                            pressed: None,
                        });
                    }
                }
            }
            // Reeling in carries on after the Angler is gone; reel_in drops it.
            if commands.disconnected && reeling.is_none() {
                return Ok(());
            }
            if signal_read.elapsed() >= SIGNAL_CHECK {
                signal_read = Instant::now();
                // A minimized or partly off-screen window can't be read; it counts as the
                // squares being gone, so the grace period applies.
                let result = signal.read();
                let read = *result.as_ref().unwrap_or(&None);
                match read {
                    None if signal_seen.elapsed() >= SIGNAL_GRACE => {
                        if let Err(error) = result {
                            return Err(format!(
                                "Pececito can't see the game window. Keep it on screen and not minimized. ({error})"
                            ));
                        }
                        report(Report::AddonMissing);
                        return Ok(());
                    }
                    None => {}
                    Some(frame) => {
                        if read == previous_read {
                            if moves.is_some_and(|moves| moves != frame.moves) {
                                run.moved(now);
                            }
                            moves = Some(frame.moves);
                            if loot_serial.is_some_and(|serial| serial != frame.loot.serial) {
                                looted |= run.looted(
                                    now,
                                    Loot {
                                        item: frame.loot.item,
                                        count: frame.loot.count,
                                    },
                                );
                            }
                            loot_serial = Some(frame.loot.serial);
                            activity = activity_of(frame.state);
                        }
                        signal_seen = signal_read;
                    }
                }
                previous_read = read;
            }
            run.see(now, activity);
            if let Some(level) = chunk.as_deref().and_then(Level::of) {
                run.hear(now, level);
            }
            run.tick(now);

            if let Some(reel) = &mut reeling {
                if self.cancel_reeling.load(Ordering::Relaxed) {
                    return Ok(());
                }
                // A cast just pressed shows up as Casting until the game starts the channel.
                let line_out = matches!(run.phase, Phase::Casting) || run.bobber_out();
                let gave_up = reel.since.elapsed().as_secs_f64() >= CAST_LENGTH;
                if !line_out || gave_up {
                    return Ok(());
                }
                let due = reel
                    .pressed
                    .is_none_or(|pressed| pressed.elapsed() >= REEL_RETRY);
                if activity == Activity::Fishing
                    && due
                    && focus_reader.has_focus()?
                    && !self.cancel_reeling.load(Ordering::Relaxed)
                {
                    keyboard.press(self.keystroke)?;
                    reel.pressed = Some(Instant::now());
                    // A press on a bite hooks it, and the channel shows a moment after.
                    run.key_pressed(now);
                }
                continue;
            }

            let key_due = run.key_due(now);
            let checked_recently =
                focus.is_some_and(|(_, checked)| checked.elapsed() < FOCUS_CHECK);
            if key_due || !checked_recently {
                let has_focus = focus_reader.has_focus()?;
                if focus.map(|(had_focus, _)| had_focus) != Some(has_focus) {
                    report(Report::Focus(has_focus));
                    if has_focus {
                        run.focus_gained(now);
                    }
                }
                focus = Some((has_focus, Instant::now()));
                if has_focus && run.key_due(now) {
                    keyboard.press(self.keystroke)?;
                    run.key_pressed(now);
                }
            }
            if looted || (run.phase, run.history.len()) != before {
                report(Report::Run(run.clone()));
            }
        }
    }
}

fn activity_of(state: PlayerState) -> Activity {
    match state {
        PlayerState::Fishing => Activity::Fishing,
        PlayerState::Busy => Activity::Busy,
        PlayerState::NoPole => Activity::NoPole,
        PlayerState::Idle => Activity::Idle,
    }
}

struct Commands {
    queued: Vec<Command>,
    disconnected: bool,
}

fn read_commands(receiver: &Receiver<Command>) -> Commands {
    let mut queued = Vec::new();
    loop {
        match receiver.try_recv() {
            Ok(command) => queued.push(command),
            Err(TryRecvError::Empty) => {
                return Commands {
                    queued,
                    disconnected: false,
                };
            }
            Err(TryRecvError::Disconnected) => {
                return Commands {
                    queued,
                    disconnected: true,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_commands_survive_sender_drop() {
        let (sender, receiver) = mpsc::channel();
        assert!(sender.send(Command::ReelIn).is_ok());
        drop(sender);
        let commands = read_commands(&receiver);
        assert_eq!(commands.queued, [Command::ReelIn]);
        assert!(commands.disconnected);
    }
}
