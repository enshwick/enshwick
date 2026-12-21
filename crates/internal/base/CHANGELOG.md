# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- Engine ids of the buff collection, its hash map and its buckets, the
  fields of a buff type, and the sizes of its impact reference and
  follow-up (#1153).
- `resources::Grow`, the sealed byte stores a content helper builds in: an
  `Output`, a `Vec<u8>` or a `&mut` of either (#1130).
- `vetoes::Verdict`, the one answer of every filter, with `From<bool>` and
  `From<Option<bool>>` (#1295).
- `game_events::NotifyEvent`, the typed notify event, with `NotifyEventType` and `SoundVolumeHint`.
- A `Field` reads and writes a `Guid`.
- `peer::MAX_NOTIFIES_PER_STEP` and `peer::PerStep`, the one per-step bound of a mod's calls the loader and the fake host share.
- `Grow::reserve` (#1136).
- `events::QuestStarted`, `events::QuestStepDone` and `events::QuestProgressed`.
- Engine ids of the client's `Music`, `Ui` and `Game` sound scenes.
- Engine ids of voiced lines, the voice languages, the ambient collection
  and its environments.
- Engine ids for the local player's state and the crafting, item transfer,
  equipment and item requests of its input.
- The rules of carried window item ids and window names the loader and the fake host refuse a window command by.
- Engine ids of the client input's waypoint request.
- Engine ids for `SlotSelection.equipment`, `EquipmentSlotData` and
  `InventorySlotId`.
- The client command rules check a join's `host:query_port` target, which the loader and the fake host share.
- The client command rules take a press, which expects only the world's own screen, and `PRESSES_PER_MOD`, how many presses one mod holds at once.
- `command_names::FEATURE`, the feature a mod reports off when its typed
  lines stop running, so the loader lists none of its commands (#1235).
- Engine ids for the prompt overrides of an interaction offer and for the
  name of an actor sequence.
- The loader's log file names, line layout and start lines, in one hidden
  module that the loader and `cargo enshwick` share.
- `resources::Output`, the lent bytes a served builder writes into, and
  `Registry::encode_into`; the value builders encode straight into them
  (#1124).
- `__internal::served_content` and `__internal::inventory_queue`: the limits on
  the content mods serve in one process and on the inventory requests that
  wait, which the loader and the fake host share (#1294).
- `__internal::wait_briefly_on_this_thread`: makes the atomic file writes of the
  calling thread wait about 30 ms per step for a file another handle holds,
  for a thread that must not stall, or a second again (#1294).
- `__internal::while_busy`: tries a file step again for about a second while
  another handle holds the file, whatever the thread's wait (#1294).
- `ui::Response`, moved here from the ui domain so the client commands answer a dialog by it, with `Response::ALL` and `Response::of_buttons`.
- `ecs::checked_fixed`, `fixed` for a position the engine can hold and
  `None` past it, also in the script namespace `ecs`.
- `rules::is_edit_box`, the edit box the loader and the fake host refuse
  build-rights and save checks by, and `rules::in_voxel_range`, where
  they let a prop or block stand.
- `resources::rekey` and `resources::rekey_value` serve a key from itself
  as a re-key of another key; the shared build routine builds a re-key's
  served read of that key without its re-keys (`Build::Unkeyed`), marks
  the re-key running on its thread and checks a re-key's arguments
  (`rekeys_another`), for the loader and the fake host alike (#1236).
- Unstable typed game event `PlayerSpawnInfoChangeEvent` with its `UniqueSceneId`, and the engine ids of the respawn point and its event.
- The catalogue ids `SCENE_RESOURCE_PLAYER_BOUNDS`, `PLAYER_BOUNDS_WORLD_MIN`
  and `PLAYER_BOUNDS_WORLD_MAX`, the box a scene keeps players in, and
  `WORLD_POSITION` with its axes `WORLD_POSITION_X`, `_Y` and `_Z` (#1299).
- `__internal::waypoints`: the waypoint watcher the loader and the fake
  share, with each player's waypoint at the last look and the rule for one
  outside the map's frame (#1187).
- `__internal::briefly`: runs one write with the calling thread's atomic file
  writes waiting about 30 ms per step for a held file, then gives the thread
  its own wait back (#1297).
- `__internal::held`: tells whether a file write failed because another handle
  holds the file (#1297).

### Changed

- `state::ModLocal` methods take `&'static self`, and its value type is `Send + Sync + 'static`.
- Its errors derive `script::ErrorKind`, so a script reads the same kinds
  without the error's `Debug` text (#1300).
- **Breaking:** `EngineFacts` is sealed, `ui::Response::ALL` and
  `schema_section::Kind::ALL` are `&'static [Self]`, and
  `services::CallServiceError` and `state::StoreFileError` name the
  errors; `services` is stable (#1295).
- A served builder's panic answers `Status::FAULTED`, which turns off
  only its resource (#1136).
- The scheduler passes on each game's first step, before its world loads
  (#1136).
- The engine ids gain `INVENTORY_ACTION_DESTROY` and lose the item action
  ids `CLIENT_PLAYER_INPUT_ITEM` and `ITEM_ACTION` to `ITEM_ACTION_TRASH`,
  which nothing reads any more.
- Under the fake host, the scheduler counts its delays and periods on the fake's clock; in the game it keeps the wall clock (#1154).
- A served builder takes `(base, out)` and returns `Option<()>`; an `Output`
  left empty fails the build (#1124).
- `Host::serve_content` and the scripts' `serve_content` name the loader's
  limit on served content in their errors (#1294).
- Needs Rust 1.100 (#1122).
- The loader and the fake host build served resources through one routine
  in `__internal::builds`, which picks and runs the patches, turns a failure
  into its outcome and decides when the first build keeps its base (#1184).
- Names kept for the process, such as a script's mod ids, are kept once
  each (#1296).

### Fixed

- Two data packs no longer share one `ModLocal` value, so each pack's `World`, `Effects`, map, input, interaction targets and buff types act under its own handle.
- A failed atomic write on a thread that waits briefly removes its temporary
  file once another program lets go of it, so none is left beside the file
  (#1294).
- In a build with the fake host's features, the scheduler counts its delays
  and periods on the fake's clock only once a fake host is installed, and on
  the wall clock before, so the loader's tests see time pass even when
  another crate of their build turns those features on.

## [1.0.0-alpha.17] - 2026-11-15

### Added

- `mods::loader_off()` and its Luau mirror list each loader part and
  feature that is off, with its reason and time (#1118).
- A test refuses an older or truncated host table before an appended slot
  is read (#1118).

### Changed

- A mod id is only `<author>.<name>`; the statuses of ABI 12.0 map to `Off`
  (#1106).

### Fixed

- `host_version` states a development build's version (#1118).

## [1.0.0-alpha.16] - 2026-11-15

### Added

- `peer`: the bounds of a peer's input, each one constant with its reason,
  and the one token bucket (`Bucket`, `Rate`, `Rated`) the loader and the
  fake host rate every input with (#1094).
- `command_names::first_word` and `command_names::command_word`: the one
  split of a typed line (#1094).

### Changed

- The helpers that read a mod's values and write the answers across the
  boundary live once here, for the loader and the fake host (#1083).
- A status the loader answers maps to each domain's error through one
  function, which also holds the rule for a status this build does not
  know (#1083).

## [1.0.0-alpha.15] - 2026-11-14

### Added

- Register explicitly scoped client-world event observations without server-world authority (#1078).
- `script::Bound`, whose `resolve` takes `&mut impl Loading`, and the
  base's own `Bound` implementations beside their types (#1053).
- The crate: what every domain of the API shares, cut out of
  `enshwick-core` (#1046).
- `BaseLoad`, the base handle `Load` holds, and `Loading`, which the
  functions below `Load` take for the mod's loader (#1046).
- `resources::serve`, the served-resource builder, and the host's resource
  reads, moved down from the content domain (#1046).
- `config::set` and `TableConfig::set` write a value of the mod's own world
  settings, checked as an edit is and raised as a change, with
  `SetSettingError` for a refusal; Luau `enshwick.config.set` (#1068).
- `events::ProgressWritten`: what became of each level or experience write
  the mod asked for, heard after the level step; Luau
  `enshwick.on("ProgressWritten")` (#1064).
- `host::caught` and `Panicked`, for a mod's callback whose panic turns
  off only the part that panicked; `host::guard`, points, served calls and
  the hook macro catch through it (#1062).

### Changed

- `load::client_game_events_of` needs the `unstable` feature and takes 0 for
  every type (#1081).
- `i18n::language` names building events among the calls about one
  player (#1067).

### Fixed

- A mid-function hook's handler, a served resource's builder and a read of
  the manifest catch a panic through `host::caught`, so a panic whose
  payload panics again on drop no longer reaches the game (#1075).
- A mid-function hook's panic faults the mod with the panic's message after
  the hook's address (#1075).

