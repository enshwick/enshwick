# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- The generated Luau definitions describe `NewBuff` and
  `enshwick.buffs.add_buff()` (#1153).
- The Luau definitions name the container calls, `ContainerPut`, the move an
  interaction carries and `hide_in_ui` in a batch.
- The Luau definitions name `enshwick.sound.play`, `stop_all` and the
  `SoundHandle` they return.
- The Luau definitions name `enshwick.sound.play_for`, `Audience` and the
  `RemoteSound` it returns.
- The generated Luau definitions describe `NewTerrainMaterial` and
  `enshwick.terrain.add_terrain_material()` (#1131).
- The Luau definitions name a stat definition's `group` and `hidden`, the
  `StatGroup` type and `enshwick.stats.description_key`.
- The Luau definitions name the window commands' fields and `ClientWindowItem`.
- Include the client command's join and leave, its password, the status's phase and the snapshot's server in generated Luau declarations.
- The Luau definitions type a client command's `"press"` kind and its `action` field.
- `cargo enshwick run` installs a mod crate, data pack or Luau mod into a
  dedicated server, starts it and prints the loader's and the mod's log lines
  until a world has loaded, then a line per mod, running or off with the
  loader's reason. Ctrl-C stops only the server it started, in order, and
  `--watch` rebuilds, reinstalls and restarts on a change in the mod's folder,
  and starts a server that exited again after the next change that builds.
  Without `--watch`, a crash makes the tool fail. It says when the server's
  `enshwick.toml` keeps fewer log lines than the run needs.
- `cargo enshwick logs [-f] [--mod <id>] [--level <level>]` prints the newest
  run's log lines, every source merged by time.
- `cargo enshwick pack zip` packages a mod crate as its release archive: the
  release DLL under `mods/<id>/`, its id, version and side checked against
  `Cargo.toml` on Windows.
- `cargo enshwick generate --from` records the executable's Steam build in
  its snapshot, from `--steam-build`, else from its kept table, else from
  Steam's appmanifest beside it, and refuses a build without a kept table
  whose Steam build none of them names.
- The Luau definitions name the dialog answer command's `answer` and `dialog` and the snapshot's `dialog`, `dialog_buttons` and `dialog_mod`.
- The Luau definitions list `enshwick.world.change_permissions` (#1135).
- Include prop placement metadata types and the reader in generated Luau declarations.
- The Luau definitions name `World.respawn_point`, `World.set_respawn_point`, `RespawnPoint`, `PlayerSpawnType` and `PlayerSpawnInfoChangeEvent`.

### Changed

- The Luau definitions carry `world.when_settled` and `Settled`, and the
  per-mod watch and snapshot reads in their docs (#1130).
- **Breaking:** the Luau definitions give filters an answer of any type, a
  player argument of any type, and errors as tables of `kind`, `message`
  and `call` (#1295).
- The Luau definitions name `Notify`, `NotifyAt`, `NotifyEvent`, `effects.notify` and `sound.on_notify`.
- The Luau definitions name the quest calls `enshwick.quests.start`,
  `advance`, `complete`, `reset`, `step` and `signal`, the `Holder` type, a
  quest step's optional `shown_when` and `done_when`, and its `objectives`.
- The Luau definitions hold the quest events, the quest reward filter and the optional quest of a reward action.
- The Luau definitions name `sound.replace` and every field `sound.change` and `sound.add` take.
- The Luau definitions name `Frame:item_slot`, `Frame:hovered_slot`,
  `TooltipLines` and `ui.extend_item_tooltip`.
- `luau` writes `Placement.account`, the builder's account key or nil.
- `cargo enshwick luau` writes the types of the local player's new client
  reads, `client_slots` and the crafting and item commands.
- The Luau definitions name the client command kind `"chat"`.
- The Luau definitions name the client command kinds `"rebind"`,
  `"set_setting"` and `"quit"` and their fields `control`, `second`, `key`,
  `setting` and `value`.
- The Luau definitions carry the snapshot's prompt target and verb and the main menu's selected character.
- The Luau definitions carry the waypoint, ping, host and Mods screen commands and the snapshot's loader screen.
- `cargo enshwick check` type-checks Luau scripts with luau-lsp 1.71.0 (#1349).
- `cargo enshwick new` on a release of Enshwick writes the requirement
  `enshwick = "1.0"`, which takes every later release of the major, instead
  of the exact `=1.0.0`. A mod loads under every loader of its major from
  the minor it was built with on.
- `cargo enshwick logs` and `run` read the log files and the loader's start
  lines through the definition the loader writes them by.
- `cargo enshwick run` reads each log level key of `enshwick.toml` on its
  own, so one bad key no longer hides the others; one bad entry in
  `log_levels` drops that whole table, as the loader does.
- `cargo enshwick pack zip` names the archive `<id>-<version>.zip`, writes the
  same bytes for the same files and prints the archive's SHA-256; the folder
  is the current one when not named.
- `cargo enshwick install` also installs a data pack or Luau mod folder, and
  removes the pack files an earlier install left that the pack no longer has,
  with the folders that leaves empty. It stops with the reason when those
  files do not read as a pack.
- Refresh the generated Luau definitions and example copies for the unavailable fishing difficulty and the regenerated engine types.
- The Luau definitions carry the new texts of `input.local_held` and
  `map.uncover` (#1124).
- The Luau definitions list `BadArgs` among the `WorldError` kinds
  (#1306).
- The Luau definitions say that `language_of` gives the host of a game
  hosted from a client the game's language (#1237).
- The Luau definitions say that the re-keys of `enshwick.content.rekey_item`
  apply at once, so a ring of items rotates (#1236).
- Needs Rust 1.100, and `new` pins Rust 1.100.0 in the new crate's
  toolchain file (#1122).
- `new` writes no `homepage` that repeats the repository, which Cargo 1.100
  warns about; the loader shows the repository in its place (#1122).
- Tests that need the game's files are ignored by default and fail without
  their variable when run with `--run-ignored` (#1296).
- `cargo enshwick generate --from` with a server build that has a kept
  table writes the typed API from the newest server build's snapshot, so
  retaking an older kept build's snapshot leaves the API as it is.
- `cargo enshwick generate --from` writes the snapshot of every reflected
  type to `reflection/` of the game data folder, and `generate` covers it by
  the `relevant.toml` of the repository it writes into, whichever tree built
  the tool.
- `cargo enshwick luau` writes the `PanelPlacement` and `Align` types, and
  `extend_screen` takes a placement table.
- The generated Luau definitions mark `enshwick.terrain.add_terrain_material()`
  and item selections unstable, and describe `enshwick.damage.causes_off()`
  (#1181).

### Fixed

- `cargo enshwick luau` writes a script method's parameter named after a
  Luau keyword as `name_`, so the definitions file parses (#1136).
- `cargo enshwick generate` writes the typed API from the newest Steam
  build's snapshot, so retaking an older build's snapshot or copying one
  from a backup no longer rolls the API back. It names each snapshot that
  records no Steam build.
- `enshwick.typed.d.luau` no longer declares again the typed game types
  `enshwick.d.luau` declares, such as `typed_FactionType`.
- `cargo enshwick types` keeps clear of the typed game types the API's
  definitions declare, by the names Luau sees.
- `changelog::join` writes an empty heading of the version in the standard
  form, with blank lines around it, also when no change file joins it, as
  for the bare heading release-plz writes (#1285).

## [1.0.0-alpha.17] - 2026-11-15

### Added

- The generated Luau definitions describe the sampler status, the client
  snapshot, client commands and the list of loader parts that are off
  (#1118).

### Changed

- The Luau definitions follow ABI 12.0: the renamed calls and fields,
  `actions.template`, `content.templates` and the world module out of
  `unstable` (#1106).
- `cargo enshwick --version` names the ABI version its mods build for, and a
  development build states its commit, as the loader does (#1114).

## [1.0.0-alpha.16] - 2026-11-15

### Added

- The Luau definitions name `world.on_join` and `Join` (#1100).
- The Luau definitions name `Actions:on_refused`, `Refused` and
  `RefusedReason` (#1094).

### Changed

- A new Rust mod's texts test asks for every text in English and Ukrainian
  only (#1103).

## [1.0.0-alpha.15] - 2026-11-14

### Added

- The Luau definitions declare `enshwick.on_client_game_type` (#1081).
- `check [dir]` checks a mod in any form: a data pack or Luau mod as
  `pack check` reads it, then every `.luau` script type-checked with
  luau-lsp against the definitions in `types/`, and a Rust mod with clippy
  for Windows; each problem prints as
  `<file>:<line>:<column>: <severity>: <message>`, and an error exits with
  1 (#1017).
- `check` downloads the luau-lsp release it was built for once into the
  user's cache folder and checks its SHA-256 when none is on the path;
  `--offline` skips the download and says so (#1017).
- The Luau definitions name `enshwick.world.language_of`, and say a
  change players' games read needs a mod or pack of side both (#1067).
- The Luau definitions name `enshwick.config.set`, `enshwick.world.stop`,
  `enshwick.map.uncover`, `uncover_all` and `enshwick.content.content_id`,
  `item_name` and `name_tag` (#1068).
- The library's `rules` and `changelog` modules hold the crate rules a mod
  workspace meets and the Keep a Changelog reader, with change files; the
  default `cli` feature holds the command and everything else, so a build
  without it is small enough for a repository's own tasks.

### Changed

- `pack check` names a misspelt or unknown field of pack data with the
  fields its place takes and the one it is near (#1017).
- The READMEs `new --luau` and `new --data` write check with
  `cargo enshwick check` (#1017).
- Depends on the internal crates `enshwick-core` and `enshwick-abi`
  instead of `enshwick`; `new` still pins `enshwick` at the same version
  (#1043).
- **Breaking:** `pin` ports only the build rows of the mod or workspace it
  runs in, every `Cargo.toml` below `--dir` (the current folder); `--repo`,
  `--data`, `--patterns`, `--from`, `--from-file`, `--steam-build` and
  `--game-version` are gone. Porting the loader's entries, the routes'
  check shapes and the typed API is the platform's
  `cargo xtask compat pin` and `cargo xtask compat patterns`.

## [1.0.0-alpha.14] - 2026-11-09

### Added

- `deps --from` reads the points a Luau mod exports from its `pack.toml`,
  its folder or the packs in a game folder's `mods/`, leaving out a pack
  whose points do not read; the Luau definitions gain
  `points.define_point` (#989).
- Each alpha carries `cargo-enshwick` for Windows and a static Linux build,
  with checksums, SBOM and build provenance, which
  `cargo binstall --git https://github.com/enshwick/enshwick cargo-enshwick@<version>`
  installs in seconds (#1018).
- `install` without `--game` or `ENSHROUDED_DIR` takes the folder Steam
  installed: the game, else the dedicated server, naming it and listing the
  others (#1018).
- `install --with-loader` puts in the loader of the tool's release, checked
  against the release's `SHA256SUMS` once and then kept in the tool's cache
  folder, and leaves a loader of another release in place with a warning
  (#1018).
- The tool says on stderr when a newer release of itself is out, asking
  GitHub at most once a day without waiting for the answer; `CI` or
  `CARGO_ENSHWICK_NO_UPDATE_CHECK` turns it off (#1018).

### Fixed

- `luau --typed` writes a game field named after a Luau keyword in brackets
  in `enshwick.typed.d.luau`; before, luau-lsp could not parse the file
  (#989).

## [1.0.0-alpha.13] - 2026-11-07

### Added

- `cargo enshwick luau --typed <file>` writes `enshwick.typed.d.luau`, a
  Luau type per generated item named by its path, such as
  `typed_ecs_Health`; `new --luau` writes it into `types/` and points the
  editor at it (#940).
- `cargo enshwick pin` writes a witness for each value a pattern's operand
  reads that no engine route finds: the nearest other instruction holding
  the value, in another function where one exists, or `one_witness` with
  the reason when none has a unique window (#946).

### Changed

- The crate's description names Enshwick as the modding framework for
  Enshrouded (#968).
- Breaking: `generate` and `pin` read the kept builds' tables and typed
  snapshots from a game data folder outside the repository, `--data` or
  `ENSH_GAMEDATA`; `generate` needs one, and `pin --write` in the enshwick
  repository refuses to run without one before it writes anything. The pin
  report names a kept table by its path in that folder (#980).
- `pin --old` ports an old build that has no table in `tables/` from what
  its anchors and engine routes find on it, and refreshes the check shapes
  from that; the report names where each section's old values come from,
  and an old executable without a table must keep the game's file name
  (#962).
- `pin --old --new` writes no loader table: it reports how the kept
  table's rows port, and still writes the mods' build rows and the routes'
  check shapes; `--steam-build` names the report's build and is no longer
  needed with `--write` (#951).

### Fixed

- `cargo enshwick generate` also takes a snapshot of a build no table is
  kept for: such a build is newer than every kept one, and among them the
  snapshot written last wins. `--from` snapshots a build no table is kept
  for, its side from the executable's name, and writes the typed API from
  it (#986).
- `cargo enshwick new` writes `enshwick` as a git dependency on the tag of
  the alpha the tool is from, since alphas are not on crates.io; a release
  still pins its crates.io version (#979).
- `pin --patterns` takes a witness only from a second use whose pattern
  reads the value, so a fixed pattern near the first use no longer drops
  it for `one_witness` (#951).
- `cargo enshwick pin` keeps the check of a `callers` route whose shape
  holds where the function starts, which the loader does not count as a
  check (#946).

## [1.0.0-alpha.12] - 2026-11-05

### Added

- `cargo enshwick luau` writes the `controls` namespace (#930).
- `cargo enshwick luau` writes the `items` and `rewards` namespaces;
  `pack schema` and `new --data` write `rewards.toml` and know the items'
  `on` table and setting references (#935).
- `cargo enshwick generate` writes the typed API from the newest server
  build's snapshot, snapshots an executable first with `--from`, and with
  `--check` fails when the committed files differ. `cargo enshwick pin`
  reports what the new build changed in the covered types and marks what
  needs a person; with `--write` in the enshwick repository it keeps the new
  build's snapshot and renames and writes the typed API again (#931).

### Changed

- **Breaking:** `cargo enshwick luau` writes the definitions of the whole
  API, with the Luau words for Rust's values, an `order` for
  `enshwick.extend`, and module names for types two modules share
  (`LootSource`, `InventoryOp`, `UnlockedSkill`, `ChangeField`,
  `ContentRename`) (#928).
- **Breaking:** `cargo enshwick new --side` takes `server` or `both`, a new
  Luau mod writes no `join` key, `cargo enshwick deps` reads `requires` and
  `after` alone, and `cargo enshwick manifest` shows the side instead of a
  join check line (#919).
- A new mod takes its settings with `on_settings`, from each world's
  `<stem>-mod-settings/<id>/settings.toml` (#917).
- **Breaking:** `cargo enshwick deps` reads schema format 3 and writes each
  exported service table as `#[enshwick::service(name = .., of = <alias>,
  version = ..)]` with checks that hold every field to the publisher's
  layout; `--luau` leaves services out and says why (#910).
- **Breaking:** `cargo enshwick deps` writes only the declarations an owner
  marks `export`, and reads schema format 2, whose head lists the owner's
  content and stat exports; an owner built with an older release asks for a
  rebuild, and a DLL in the folder that does not read is left out with that
  line, not the whole run (#883).
- **Breaking:** `cargo enshwick new` writes `exports` with `content:` names
  (#883).
- **Breaking:** `cargo enshwick deps` reads an owner's schemas from the
  entries its points, events and calls write into the DLL's `.enshpt`
  section, beside the head of its `declare_mod!`. An owner built with an
  older release, or a damaged section, fails with the reason and asks for
  a rebuild (#868).

### Added

- `cargo enshwick pin` refreshes the `check` shapes of the engine routes for
  the side it ports, so a hook needs no table row on the new build (#920).
- `cargo enshwick pin` takes a symbol the old table's own pattern finds once
  on the new build, and reads its code bytes again there (#914).
- `cargo enshwick new --enshwick-rev <commit>` builds the new mod on a
  commit of the platform's `main` branch from git (#696).

- The `body:<rva>` pick of `pin --patterns`: a symbol checked by its whole
  function, found through the call at `rva` (#710).

- `cargo enshwick manifest` lists what the mod exports (#783).

- `cargo enshwick luau` declares `enshwick.deps`, and says that
  `define_event` takes a local name (#788).

- `cargo enshwick deps [<alias>]` writes every point, call and mod event a
  dependency offers into `src/deps/<alias>.rs`, each declared by its local
  name with `of = <alias>`, and with `--luau` into `deps/<alias>/` (#803).

### Changed

- **Breaking:** `cargo enshwick point`, `call` and `event` are gone;
  `cargo enshwick deps` writes what they wrote (#803).

- `cargo enshwick new` declares the settings with `#[enshwick::config]`, and
  the new crate no longer depends on serde (#795).

- `cargo enshwick new` writes `exports` and `requires` into the new mod's
  `Cargo.toml` as comments, beside `recommends` and `breaks` (#792).

- **Breaking:** `cargo enshwick new` writes the mod's id, side and name into
  `[package.metadata.enshwick]` of its `Cargo.toml`, and `pin` reads and
  writes mods' build rows there, `[[package.metadata.enshwick.builds]]`,
  instead of in `manifest!` (#759).

- The `body` pick of `pin --patterns` writes a short window that finds the
  function and a hash of its whole code, never the code itself; a window
  over more than half of the function asks for `body:<rva>` (#710).
- `cargo enshwick new` writes a crate with a toolchain file, build flags,
  lints, texts and tests. Mod names are in
  title case (#696).

### Fixed

- `cargo enshwick pin` drops a constant read through a symbol it drops, with
  a note, instead of failing on the table it writes (#914).
- `cargo enshwick manifest` fails with the reason for a DLL whose
  declarations do not read, which the loader keeps off; before, it showed
  the mod as if it worked (#906).
- `Error::is_unread` tells a damaged point section or one of another format
  from other errors (#906).
- `cargo enshwick pin --report` writes the report before the tables, so a
  report that cannot be written leaves every file as it was (#694).
- `cargo enshwick install` builds a Windows DLL on every host, through
  `cargo xwin` off Windows, and names the missing target or tool (#695).
- `cargo enshwick manifest` resolves the mod's imports only from its own
  folder and the system folder, never from the current directory or `PATH`,
  and names the system's error when the mod does not load (#869).

## [1.0.0-alpha.11] - 2026-10-28

### Changed

- `enshwick.d.luau` marks the `world` namespace, `enshwick.caller` and the
  `PlayerDied` event unstable, and the Rust that `point` and `call` write
  names `enshwick::abi::SkillNode` (#643, #649).

## [1.0.0-alpha.10] - 2026-10-28

### Added

- `cargo enshwick point`, `event` and `call` know `KnowledgeId` and
  `SkillNode`, and the Luau modules they write read every id type as
  itself (`item_id`, `recipe_id`, `knowledge_id`, `skill_node`,
  `player_key`), so a script can change an answer of an id type (#619).

## [1.0.0-alpha.9] - 2026-10-27

### Added

- `cargo enshwick pin` ports a constant in a `cell` with the value read
  from the new executable at its symbol, and flags it for a human when
  that value changed (#603).

## [1.0.0-alpha.8] - 2026-10-27

### Added

- `cargo enshwick new --luau --game <game>` writes the game's own types
  beside the API's definitions, in `types/game.d.luau`, and points
  luau-lsp at them; `cargo enshwick types --luau` keeps every type clear of
  the names the API's definitions export, and
  `cargo_enshwick::luau::type_names` lists them (#583).
- `cargo enshwick call <call> --luau` writes a call's Luau module
  (`cargo_enshwick::points::luau_call`); it refuses a call whose input holds
  a value type or an enum (#577).
- `cargo enshwick call <call>` writes the Rust declaration of another mod's
  call from the server's schema (`cargo_enshwick::points::rust_call`) (#574).
- `cargo enshwick event <event>` writes a mod event's Luau module from the
  owner's schema (`cargo_enshwick::points::luau_event`) (#571).
- `cargo enshwick point --luau` writes a point's Luau module for a Luau mod
  (`cargo_enshwick::points::luau`), with each field's place in the owner's
  layout (#569).
- `cargo enshwick new --data` shows a selection of items by category in
  the commented `items.toml` (#558).
- `cargo_enshwick::luau::definitions` writes the API's Luau definitions
  (#543); `cargo enshwick luau` writes them to a file, and
  `cargo enshwick new --luau` starts a Luau mod (#545).

## [1.0.0-alpha.7] - 2026-10-26

Released beside `enshwick` 1.0.0-alpha.7, with no changes of its own.

## [1.0.0-alpha.6] - 2026-10-26

### Fixed

- `cargo enshwick point` refuses a point schema whose names, types or
  `repr` would leave their place in the generated definition, so another
  mod's DLL cannot put code into the extending mod's crate (#512).

### Added

- A library target, `cargo_enshwick::points`, reads schemas from DLLs and
  text and writes definitions, with a typed `SchemaError` (#512).

## [1.0.0-alpha.5] - 2026-10-26

### Added

- `cargo enshwick new --data` starts a data pack (#495).

## [1.0.0-alpha.4] - 2026-10-26

Released beside `enshwick` 1.0.0-alpha.4, with no changes of its own.

## [1.0.0-alpha.3] - 2026-10-26

### Added

- `cargo enshwick point <mod>:<point> --from <dll|folder|schema>` writes
  the Rust definition of another mod's extension point from the owner's DLL,
  with compile-time checks against its layout (#394).

### Changed

- `cargo enshwick new` takes an `<author>.<name>` id and names the crate
  and folder after the name (#378).
- Errors carry context: each names the file or step it was working on (#379).

## [1.0.0-alpha.2] - 2026-10-26

No changes of its own. Released with `enshwick`.

## [1.0.0-alpha.1] - 2026-10-26

The first version on crates.io (#347).
