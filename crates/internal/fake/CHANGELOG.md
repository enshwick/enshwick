# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `FakeHost::without_world_reads` plays a build whose table lacks the
  world's reads, so a test sees inventory, buff and entity reads fail on the
  game thread (#1295).
- The rebind, setting and quit client commands, refused as the loader
  refuses them: a rebind of a control the mod did not declare or bits no
  key holds, a setting of a mod the test did not load or whose key or
  value is not UTF-8, and a quit in a world, beside a join or with an
  expected screen.
- `FakeHost::game_settings` lays out the game settings as the current build
  does, so `Load::game_settings` resolves in a mod's test, and
  `Installed::set_default_game_settings` fills them with the dedicated
  server's Default preset (#1305).
- `FakeHost::without_saves` plays a build without the save code: a save and
  a save hold answer unavailable, as on the loader (#1305).
- `FakeHost::world_box` sets the box the world's scene keeps entities in; a
  teleport past it answers `Status::OUTSIDE_WORLD`, as the loader does.
  Without it the fake keeps the game's box, 0 to 10,240 m across and 0 to
  2,560 m high, so a teleport there that the game refuses fails in a mod's
  test too (#1299).

### Changed

- **Breaking:** `hover_slot` takes the item's own entity as an
  `Option<Entity>` (#1300).
- Doc examples build entities with `Entity::from_raw`, never the hidden
  `Entity::from_engine` (#1300).
- `Installed::interaction` asks the item filters about a move of type
  `Destroy` as a trash of the source stack, as the loader does.

### Fixed

- The fake host refuses component, buff and game settings reads off the game
  thread, as the loader does (#1295).
- A client command waits beside another mod's of the same kind, waypoint,
  ping, or crafting or item request, and a mod reads and cancels only its
  own commands, as the loader keys them (#1287).
- A save asked while no world runs answers unavailable, and one off the
  game thread answers wrong thread, as on the loader (#1305).
- A destroy of entity 0 answers `Status::BAD_ARGS`, as the loader does
  (#1306).
- The fake host refuses served content past the loader's limit of 3072 contents
  or 512 MiB, as the loader does (#1294).
- The fake host answers `BUSY` to `inventory_submit` while 4096 requests wait,
  as the loader does (#1294).
- A data pack or another mod is refused an event, point, content id, stat or
  affix in the namespace of the mod under test, as the loader refuses it (#1296).
- `set_config` takes a list element key such as `per_level[2]` (#1296).
- A dialog of a data pack or another mod names its owner, `test.mod-<handle>`,
  in the client snapshot (#1296).
- A data change is read before the phase, so a malformed one after init is a
  bad request, and an affix's owner is checked before the phase, as on the
  loader (#1296).

