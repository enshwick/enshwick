# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `Load::on_notify` hears every notify event the server raises but its visual effects, a type the crate does not name included.
- Behind `unstable`: `sound::play`, `sound::stop_all`, `Place`, `Play`, `SoundHandle`,
  `SoundState`, `PlayFailure`, `MAX_FADE`, `MAX_STARTS` and `Sounds`, the
  namespace a script reaches them through.
- `NewVoiceover`, `VoiceLine`, `VoiceoverId`, `NewMusic`, `MUSIC_VOLUME`
  and `DAY`, with the base handle's voiced lines and music.
- Behind `unstable`: `sound::play_for`, `Audience`, `RemoteSound`, `MAX_PLAYS` and
  `MAX_RADIUS`, with `Sounds::play_for` for scripts.
- Every value and the takes of a sound container in `SoundChange`, `Load::replace_sound`, and mod sounds from WAV, FLAC, Ogg Vorbis and MP3 encoded as `FramelessQOA`, with several takes each.
- `Frame::item_slot`, `Frame::hovered_slot`, `SlotInput`, `TooltipLines` and
  the Luau mirror: `frame:item_slot`, `frame:hovered_slot`.
- `Frame::back`, and `frame:back()` in Luau: true in a window's body in the
  frame the player pressed Back (Escape, or B on a gamepad) over it.
- `PanelPlacement` and `Align` place a screen panel along its edge and away
  from it; `Load::extend_screen` takes one beside an `Edge`. Unstable.

### Changed

- Its errors derive `script::ErrorKind`, so a script reads the same kinds
  without the error's `Debug` text (#1300).
- **Breaking:** `Frame::play` returns a `UiError`, with `UiError::Missing` for
  a sound container that neither the game's archive nor a mod holds (#1295).
- `Load::add_sound` returns `AddedSound`, `NewSound` takes `takes` and `container`, and `SoundChange` is no longer `Copy`. Breaking.
- With the `unstable` feature, `Frame::item_slot` slots drawn one after another sit side by side, as in the game's inventory grids: three to a row in a screen extension's panel, five in a window. A screen extension's panel is wider, to hold three.
- `Response` lives in the base domain; `ui::Response` names it as before.
- Needs Rust 1.100 (#1122).
- The sound tests hash through the API's one FNV-1a (#1296).

### Fixed

- `Ui::set_markers` refuses a marker whose position is not finite or at
  2^31 metres or more on an axis, and the mod's markers stay as they were.
- `sound::play`, `sound::play_for` and a sound's `set_position` refuse
  such a position too, and a near audience centred there.

## [1.0.0-alpha.17] - 2026-11-15

### Changed

- A sound and its playing are one kind of request (#1106).

## [1.0.0-alpha.16] - 2026-11-15

### Changed

- Interface errors map the loader's statuses through the shared status rule
  (#1083).

## [1.0.0-alpha.15] - 2026-11-14

### Added

- The crate: the ui domain, the interface and sound, cut out of
  `enshwick-core`, with its `Bound` implementations (#1055).
- `__load`, the method traits of each module that core's `Load` forwards
  to, `__internal`, what core calls here and a mod must not, and
  `__fake`, what the fake loader reads here (#1055).

### Changed

- `enshwick-world` is a dependency only with `unstable`, which the map
  markers and the typed actions need (#1056).

