# Changelog

## [1.4.1](https://github.com/acidtib/pececito/compare/v1.4.0...v1.4.1) (2026-12-06)


### Bug Fixes

* resolve fishing, detection, UI, addon, and installer issues ([#46](https://github.com/acidtib/pececito/issues/46)) ([b947c16](https://github.com/acidtib/pececito/commit/b947c1644011be89290f0f83fcb8d0ee5dd007a4))

## [1.4.0](https://github.com/acidtib/pececito/compare/v1.3.0...v1.4.0) (2026-11-17)


### Features

* **pececito:** add icons, color and busy states to buttons ([4fb00f4](https://github.com/acidtib/pececito/commit/4fb00f4ca754cc865d35f6ba4fd45ec6bd253857))
* **pececito:** check for updates daily and restart into a new version ([a9b59a6](https://github.com/acidtib/pececito/commit/a9b59a6e9f87fca1d54f2b0bc4e5333d30530a43)), closes [#20](https://github.com/acidtib/pececito/issues/20)
* **pececito:** give the addon its own section in settings ([927f021](https://github.com/acidtib/pececito/commit/927f0219a54a2cf90c8cf8f334b74bd1c31c7578))
* **pececito:** show the game connection as a status icon with a pulse while waiting ([e3b9465](https://github.com/acidtib/pececito/commit/e3b9465fa2e74ccffd7929d7950264634fa5a8d1))


### Bug Fixes

* **addon:** report no fishing pole while in combat or casting ([c8cc8a0](https://github.com/acidtib/pececito/commit/c8cc8a0f8b7629882b64eec4987fb82531e29dee))
* reopen the window where you left it on Wayland ([a198416](https://github.com/acidtib/pececito/commit/a198416394b35c091e9d16c8e8134aff61dcde4d)), closes [#21](https://github.com/acidtib/pececito/issues/21)

## [1.3.0](https://github.com/acidtib/pececito/compare/v1.2.0...v1.3.0) (2026-11-16)


### Features

* **pececito:** show the session's loot in place of the casts list ([d211479](https://github.com/acidtib/pececito/commit/d21147963d9a0614d83453bb5baa3513e9beace8))


### Bug Fixes

* reel in the line when the time limit ends a session ([5bc1090](https://github.com/acidtib/pececito/commit/5bc1090febc3c07d5d9c941543fe65f311f5e9c1))

## [1.2.0](https://github.com/acidtib/pececito/compare/v1.1.1...v1.2.0) (2026-11-16)


### Features

* **pececito:** scroll recent casts to show the whole session ([#25](https://github.com/acidtib/pececito/issues/25)) ([337f8b9](https://github.com/acidtib/pececito/commit/337f8b95b7bf10642adc0e7b31da8fe12345d31e))
* **pececito:** show item icons in the casts list ([#27](https://github.com/acidtib/pececito/issues/27)) ([3effacb](https://github.com/acidtib/pececito/commit/3effacbd28aff43f202371699cc063c3d4835c7e))

## [1.1.1](https://github.com/acidtib/pececito/compare/v1.1.0...v1.1.1) (2026-11-15)


### Bug Fixes

* **addon:** stop erroring in combat on secret values ([050aa2b](https://github.com/acidtib/pececito/commit/050aa2b2e652d18fbdaffb66ffa8a142e44bfaa7))

## [1.1.0](https://github.com/acidtib/pececito/compare/v1.0.0...v1.1.0) (2026-11-15)


### Features

* **game:** name fishing loot before the game saves its names ([01f05a2](https://github.com/acidtib/pececito/commit/01f05a2d13730a152288e89c3661a22fde7b9ffe))

## [1.0.0](https://github.com/acidtib/pececito/compare/v0.3.0...v1.0.0) (2026-11-15)


### ⚠ BREAKING CHANGES

* **addon:** the app no longer reads the first release's three squares. Update the addon from the app and type /reload in the game.

### Features

* **addon:** send data to the app as a strip of three-bit cells ([3f12ed7](https://github.com/acidtib/pececito/commit/3f12ed76ed6dd088e741e585af181638fde70396)), closes [#12](https://github.com/acidtib/pececito/issues/12)
* pause fishing when the player moves ([0122ad2](https://github.com/acidtib/pececito/commit/0122ad20271e6288f83d440b767d9b8ec6d2dbbb)), closes [#16](https://github.com/acidtib/pececito/issues/16)
* **pececito:** check for and install new releases from settings ([9640d1a](https://github.com/acidtib/pececito/commit/9640d1a68e7480bd26e3fe4a2a8bf3595fa52f58)), closes [#17](https://github.com/acidtib/pececito/issues/17)
* **pececito:** count the cast down from 30s ([82a8201](https://github.com/acidtib/pececito/commit/82a820199fcf69e538f061589d0cb7b4e084ee82)), closes [#13](https://github.com/acidtib/pececito/issues/13)
* show the addon version in settings and offer update only for an older addon ([b23b51a](https://github.com/acidtib/pececito/commit/b23b51a3e24dbcfd0ce967f7a7861b3aad45d776)), closes [#14](https://github.com/acidtib/pececito/issues/14)
* show what each hook caught in recent casts ([5841c0a](https://github.com/acidtib/pececito/commit/5841c0a06b812b7c858212ff91a92c8f18d8d2c8)), closes [#15](https://github.com/acidtib/pececito/issues/15)


### Bug Fixes

* **fishing:** recast after a missed bite and follow a hand cast while looting ([a5da3b5](https://github.com/acidtib/pececito/commit/a5da3b534b933a8de89b69236cf1d84843bb287a))
* fit long errors in the status card ([9c6db9a](https://github.com/acidtib/pececito/commit/9c6db9aa5158715ff7fd30fabe9936b1ff3ae521))
* **game:** keep fishing when another window closes during a scan ([20bf0be](https://github.com/acidtib/pececito/commit/20bf0be5407ce816c236204f16f8e777d3b400be))
* keep the installed app when an update fails to unpack ([8bb4870](https://github.com/acidtib/pececito/commit/8bb4870cad5f5b9025febcf8ca4811397fdc0995))
* **pececito:** fill the wait bar as the cast goes on ([a8c8f60](https://github.com/acidtib/pececito/commit/a8c8f605bfbabdbdef0aacf7e6a7ac1c277129e5))
* **pececito:** show a hooked cast once its loot lands ([779d644](https://github.com/acidtib/pececito/commit/779d6447ee164805d0db8809ebcc9179900952fe))
* say finding the game isn't supported on windows and open the settings file there ([ae493da](https://github.com/acidtib/pececito/commit/ae493dab3d13d46f14f2d05307fd055443a7f15b))
* tell an outdated addon and an unreadable game window from an unloaded addon ([4eedb91](https://github.com/acidtib/pececito/commit/4eedb916bfd4d1edbed24af6bb568c1c68c90dff))

## [0.3.0](https://github.com/acidtib/pececito/compare/v0.2.0...v0.3.0) (2026-11-15)


### Features

* install the latest linux release with a curl script ([6268f56](https://github.com/acidtib/pececito/commit/6268f564c946d1721ef97ff8b6039241ca324269))

## [0.2.0](https://github.com/acidtib/pececito/compare/v0.1.0...v0.2.0) (2026-11-15)


### Features

* fish by listening for the splash and pressing the fishing key ([876dc4d](https://github.com/acidtib/pececito/commit/876dc4d183abff9dee44ae36a442ca5d8a656be4))
* have KWin remember the window position on KDE Wayland ([7e1f02f](https://github.com/acidtib/pececito/commit/7e1f02f7e629585b28d74df2ca74271ba150373b))
* **pececito:** give the windows build an icon and no console window ([fb97871](https://github.com/acidtib/pececito/commit/fb978714c04be7d3c054126ea9a6664c418a5a9d))
* **pececito:** pick how long to fish next to start and open the settings file ([5636c2a](https://github.com/acidtib/pececito/commit/5636c2a574424093932770f54cff37f280dc5083))
* **pececito:** show the logo, name and version at the bottom of settings ([dc289fe](https://github.com/acidtib/pececito/commit/dc289fe21b3083f0ab34c93d3888012309f9ae0f))


### Bug Fixes

* **pececito:** show the hand cursor over clickable controls ([fd67d13](https://github.com/acidtib/pececito/commit/fd67d13ce4307bfbdc47827be7d016abd35524ea))
