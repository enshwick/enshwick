# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `buffs::NewBuff` describes a buff type of a mod's own, a copy of a vanilla
  type, for `Load::add_buff`; `buffs::BuffLayout`, `BUFF_COLLECTION` and
  `BUFF_COLLECTION_RESOURCE` name the game's buff collection. Unstable
  (#1153).
- `World::when_settled`, `Settled` and `Settled::standing`: a wait for a transaction's placed
  props, bounded, from the mod's scheduler (#1130).
- `world::PlayerRef` names one player by account key, character or
  `Player`, and the map, chat, notice, build-right and respawn calls take it
  (#1295).
- `terrain::NewTerrainMaterial` describes a terrain material of a mod's own,
  for `Load::add_terrain_material` (#1131).
- `WorldError::BadArgs`, "an argument is malformed or unknown to this
  game build": what a world call returns for a malformed value, a value
  past its bounds or a name the build does not know (#1306).
- `World::change_permissions` takes and gives a player's permission bits
  on the server, on top of their user group (#1135).
- Add unstable World::prop_placement_info with copied template and optional declared local corners, without creating a prop or transaction.
- Unstable `World::respawn_point`, `World::set_respawn_point`, `RespawnPoint`, `PlayerSpawnType` and `WorldError::NotASpawnPoint`.

### Changed

- **Breaking:** `World::shroud_time`, `World::change_shroud_time` and
  `World::in_shroud` are `World::fog_resistance`,
  `World::change_fog_resistance` and `World::in_fog`, after the game's
  `FogResistance`; Luau takes the same names (#1282).
- Its errors derive `script::ErrorKind`, so a script reads the same kinds
  without the error's `Debug` text (#1300).
- Doc examples build entities with `Entity::from_raw`, never the hidden
  `Entity::from_engine` (#1300).
- **Breaking:** `World::entities`, `near` and `containers` return
  `Result<_, WorldError>`, and `set_label` and `altars::set_base_limit`
  return typed errors (#1295).
- **Breaking:** `on_join` and `on_rename` take a rule that answers anything
  `Into<Verdict>` (#1295).
- **Breaking:** `GameSettings::read` returns a `SettingsRead`,
  `PlayerPermissions::ALL` is `&'static [Self]`, `World::component` is
  unstable, `BuffLayout` leaves the stable surface and `NewBuff::saved` is
  gone (#1295).
- **Breaking:** in Luau, `map.uncover` takes a vector and the fog of war's
  methods stay on its own object (#1295).
- `World::when_settled`'s handler belongs to the game the wait was asked
  in (#1136).
- `Load::add_buff` hands the buff type to the loader's one patch of the buff
  collection instead of serving a patch of the mod's own. Unstable.
- A typed resource's served change encodes straight into the lent
  `Output` (#1124).
- `Map::uncover` states that a client that hosts uncovers its own player's
  fog itself (#1124).
- A call the loader refuses for a malformed argument, and the safe layer's
  own checks of its arguments (positions not finite, empty boxes, account
  0), return `WorldError::BadArgs` instead of `WorldError::Refused`
  (#1306).
- `GameSettings::change` and `keep` return `WorldError::BadArgs` for a
  factor or length the game cannot take (#1306).
- The `World::language_of` docs say that the host of a game hosted from a
  client reads the game's language (#1237).
- Needs Rust 1.100 (#1122).
- `WorldError::OutsideWorld` also answers a teleport past the box the
  world's scene keeps entities in (#1299).
- A writable type's name is kept once for the process however often it is
  resolved (#1296).
- `terrain::NewTerrainMaterial` and its `Load::add_terrain_material` need the
  `unstable` feature. Breaking (#1181).
- `Map::waypoint` and `Map::snapshot` read the waypoint through the
  loader, and `Load::on_waypoint` hears the loader's
  `Event::WAYPOINT_CHANGED` in place of its own look every tenth of a
  second. On a build without waypoints, `on_waypoint` no longer fails: the
  loader lists the waypoints as off and the handler is never called (#1187).
- `World::when_settled` waits through the loader's
  `HostApi::transaction_settled`. Its handler runs after the step that
  writes the transaction whole, and opening the world no longer subscribes
  a tick for the mod. When the world ends, it runs with the transaction
  failed or expired, never in the next game.
- `Settled::props` still lists the props of a transaction whose undo data
  expired, so `Settled::standing` gives its first prop.

### Fixed

- Read a missing world fishing difficulty as `GenericDifficulty::Unavailable`, and refuse writes to that setting when the field is absent instead of writing padding.
- Accept terrain operations within the running world's reflected bounds instead of assuming its former height.
- `World::can_build` and `World::persists` refuse a corner at 2^31 metres
  or more on an axis, as well as one not finite; `Weather::at` gives `None`
  for such a position.

## [1.0.0-alpha.17] - 2026-11-15

### Changed

- The world module leaves `unstable`, except props, build rights, captures
  and transactions (#1106).
- `World::broadcast` sends through `chat_all`, and a chat to account 0 is
  refused (#1106).
- Building zone checks and positions are in metres; `DaytimeInfo` times
  name their unit; `AccountAction::Unban` and `altars::set_base_limit`
  replace `UnBan` and `set_base_cap` (#1106).

## [1.0.0-alpha.16] - 2026-11-15

### Added

- `world::Join`, the account a join rule decides on, with its key (#1100).

### Changed

- The check of a terrain edit lives once here, for the loader and the fake
  host (#1083).
- World and fog of war errors map the loader's statuses through the shared
  status rule (#1083).
- `Player::is_admin` asks `PlayerInfo::admin`, the one test of an
  administrator (#1094).

## [1.0.0-alpha.15] - 2026-11-14

### Added

- Add `typed::EventType::on_client` while retaining server event behavior (#1078).
- The world domain's `Bound` implementations, beside their types (#1053).
- The crate: the world domain, cut out of `enshwick-core` (#1050).
- `__load`, the method traits of each module that core's `Load` forwards
  to, and `__fake`, what the fake loader and core's tests read here
  (#1050).
- `World::language_of` gives the language a player reads the game in, for
  a mod's own texts to that player outside an action's request; Luau
  `enshwick.world.language_of` (#1067).
- `World::stop` stops a dedicated server the way Ctrl+C does, final save
  included, for a timed restart; Luau `enshwick.world.stop` (#1068).
- `Map::uncover` and `Map::uncover_all` uncover a player's fog of war
  through the loader on the player's client; Luau `enshwick.map.uncover`
  and `uncover_all` (#1068).

### Changed

- `typed::EventType::on_client` never runs its handler on a dedicated
  server, where it answers without an error (#1081).
- `World::set_level`, `set_experience` and `add_experience`: the mod hears
  each write's outcome after the level step through `ProgressWritten`
  (#1064).

### Fixed

- `World::tell` and `World::notify` log a line for the console or a remote
  caller, which has no account and gets nothing; `notify` answers the new
  `Notice::Nobody` for them instead of `Notice::Chat` (#1067).

