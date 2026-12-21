# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `Interaction::new`, `Interaction::with_item` and `Interaction::with_position` build an interaction for a test of a filter; with the `unstable` feature, `Interaction::with_moved` and `Move::new` add the move it carries.
- `Interaction::moved`, `Interaction::transfer`, `interactions::Move`,
  `interactions::Transfer` and `interactions::InventoryActionType`: what a
  player's move moves and its kind, with the `unstable` feature.
- With the `typed` feature, `Input::binding`, `Input::rebind` and
  `Input::reset_binding` read and rebind the game's own controls on a
  client, with `input::Binding`, `input::BoundKey` and
  `input::BindingError`; Luau `enshwick.input.binding`, `rebind` and
  `reset_binding`. Unstable.
- `Placement::account`, the builder's account key, which a new character
  of the same player keeps; `None` where the loader cannot tell.
- `input`: the local player's position, look, vitals and action bar slot in
  `ClientSnapshot`, `Input::client_slots` and the crafting and item
  commands of `CommandAction`.
- `input`: the client command `CommandAction::Chat` and its Luau kind
  `"chat"`.
- `input`: the client commands `CommandAction::Rebind`,
  `CommandAction::SetSetting` and `CommandAction::Quit`, their Luau kinds
  `"rebind"`, `"set_setting"` and `"quit"`, `CommandAction::MAX_SETTING`
  and the cancel reason `CancelReason::ChangeRefused`.
- Client commands that press, pick in and type into a carried window, its item listing, and their Luau kinds and type.
- The client snapshot's prompt target and verb and the main menu's selected character, in Rust and Luau.
- Client commands to set, clear and ping the waypoint, host a world and open the Mods screen, and the snapshot's loader screen.
- `CommandId::as_u64` and the Luau names of command outcomes and loader pages.
- `unstable`: `CommandAction::Join`, `CommandAction::Leave`, `Password`, `CommandState::Failed` with `JoinFailure`, `CommandStatus::phase` with `JoinPhase` and `ClientSnapshot::server`, with their Luau kinds `"join"` and `"leave"`, the status's `phase` and the snapshot's `server`.
- `unstable`: `CommandAction::Press { action, hold_ms }`, with its Luau kind `"press"` and the command's `action` field, the game action's game name.
- `interactions::Verb`, the game's interaction verbs, and
  `interactions::ObjectPrompt`, the prompt of a mod's objects (unstable).
- `CommandAction::AnswerDialog`, its Luau kind `answer_dialog`, and the snapshot's `dialog`, `dialog_buttons` and `dialog_mod`.
- `WindowMap` and `Window::map`, with the `M` and `K` lines of a window's
  text, `ItemView::Map`, `MapView::run_at` and the bounds `MAX_MARKERS` and
  `NEAR`; a window refuses a second map, a marker whose values do not fill
  its action and a point action that does not take three numbers (#1143).

### Changed

- `interactions::Interaction` is `#[non_exhaustive]`: code outside enshwick builds one with `Interaction::new`, so a field appended later leaves it as it is.
- With the `unstable` feature, `interactions::Interaction` has a new public
  field, `moved`: code built with it that writes an `Interaction` as a struct
  literal names `moved: None`.
- Its errors derive `script::ErrorKind`, so a script reads the same kinds
  without the error's `Debug` text (#1300).
- Doc examples build entities with `Entity::from_raw`, never the hidden
  `Entity::from_engine` (#1300).
- Opening `Input` starts the client snapshot's reads, so the first
  `client_snapshot` after an interface step answers (#1130).
- **Breaking:** `on_craft` and `on_build` take a filter that answers
  anything `Into<Verdict>`; `BuildVerdict` is gone (#1295).
- **Breaking:** `on_chat` takes a filter that answers anything
  `Into<ChatVerdict>`, which a `bool` and a `Verdict` convert to (#1295).
- **Breaking:** `console` is stable and its error is `RunLineError` (#1295).
- `CommandAction::Trash` is an item transfer of type `Destroy`, not an item
  request: a server mod refuses it in its interaction filter, not with an
  item filter on `Trash`. `CommandAction::Equip` says that an item of
  another kind than the equipment slot is refused.
- `Placement::account` is `None` only in the prediction of a client that
  joined a server, and on the server for a character made in the step under
  way; a client that hosts the game gives its own prediction its player's
  account.
- An item or template argument typed on a console takes a name in another
  case when one item or template has it, and a name several share is
  refused with their GUIDs, at most eight and then how many more (#1134).
- Opening the input starts the local player's held reads, and
  `Input::local_held` names every case it answers `None` (#1124).
- A client command with an argument the build does not know, such as an
  equipment slot, screen or game action name, returns
  `WorldError::BadArgs` instead of `WorldError::Refused` (#1306).
- Needs Rust 1.100 (#1122).
- A mod whose actions take a template reads the vanilla template names on a
  thread of its own as the world loads, not on the game thread at the first
  console line that names one (#1296).

### Fixed

- `CommandAction::Trash` says an item filter on trash refuses it too, as the
  backpack's Delete (#1300).
- `CommandAction::Equip` says an item a `MoveItem` took out of the equipment
  moves back into the equipment slot it left, heard as an item transfer
  (#1300).
- A handler that panics in a typed line reports the mod's feature
  `commands` off to the loader, which names it on the Mods screen and lists
  the mod's commands no more (#1235).

## [1.0.0-alpha.17] - 2026-11-15

### Added

- `Input::local_status()`, `Input::client_snapshot()` with its
  `highlighted_recipe()`, and `Input::client_command()`,
  `cancel_command()` and `command_status()` with `CommandAction`,
  `CommandState` and `CancelReason`, and their Luau mirrors (#1118).

### Changed

- `Arg::template` and `Value::Template` name a template, which a window
  lists by name; a run answers `ActionCall::ALLOWED` from its rights alone,
  and carried controls follow those rights (#1106).

## [1.0.0-alpha.16] - 2026-11-15

### Added

- `Actions::on_refused`, `Refused` and `RefusedReason`, and the script's
  `on_refused` (#1094).

### Changed

- Commands and console lines map the loader's statuses through the shared
  status rule (#1083).
- Every reader of a typed line and of the interface's values lives in one
  module, and a value is checked once at the boundary (#1094).
- `Registry::allowed` runs once per run (#1094).

### Fixed

- Answer an interface run whose text is longer than its argument takes with the argument's bound instead of a refusal without a reason (#1085).
- Arguments from the interface that do not decode answer with the usage, not
  the text of a missing right (#1094).
- `Action::admins` is the permission to kick and ban, so it holds beside an
  `allow` (#1094).

## [1.0.0-alpha.15] - 2026-11-14

### Added

- The crate: the actions domain, cut out of `enshwick-core`, with its
  `Bound` implementations (#1054).
- `__load`, the method traits of each module that core's `Load` forwards
  to, `__internal`, what core calls here and a mod must not, and
  `__fake`, what the fake loader reads here (#1054).

### Changed

- `enshwick-inventory` is no longer a dependency: the console's item
  check asks `enshwick-content` (#1056).
- A chat filter's panic warning names the panic's message; the chat filter
  and the typed lines catch through `host::caught` (#1062).

### Fixed

- An item argument's GUID is checked exactly for a mod's item too, not only
  by the game id it shares (#1068).

