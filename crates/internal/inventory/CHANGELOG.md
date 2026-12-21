# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `Load::add_container` and `Load::container_rule`, the containers a mod adds
  and which stacks containers take, and `Batch::hide_in_ui` and
  `Inventories::show_pickup` for the game's pickup message, all with the `unstable` feature.
- `Effects::notify` (unstable) raises a `Notify`, a notifier `NotifyAt` a place or an entity, bounded by `MAX_NOTIFIES_PER_STEP` a step.
- `StatDef::group`, `StatDef::in_group` and `StatGroup` (unstable),
  `StatDef::hidden` and `description_key`, carried in `StatSpec`'s new
  `group` and `flags`.
- `damage::causes_off`, `DamageCause::to_abi` and `DamageCause::from_abi`
  (#1181).

### Changed

- **Breaking:** `stats::builtin::DAMAGE_SHROUD` and `RESISTANCE_SHROUD` are
  `DAMAGE_FOG` and `RESISTANCE_FOG`, after the game's `MagicalFog` damage,
  with the ids `enshwick:damage_fog` and `enshwick:resistance_fog`. Stat
  modifiers a world saved and item stats under the old ids no longer apply
  (#1282).
- `effects::Effects` is one pointer to what the mod resolved once, whatever features it resolves, so a copy stays cheap as features are appended. Its methods take `self` instead of `&self`, so code that names one as a function item takes an `Effects` by value.
- Its errors derive `script::ErrorKind`, so a script reads the same kinds
  without the error's `Debug` text (#1300).
- Doc examples build entities with `Entity::from_raw`, never the hidden
  `Entity::from_engine` (#1300).
- `Stats::watch` is per mod: one mod's stop leaves another's watch (#1130).
- **Breaking:** every `Reader` read, `Inventories::count` and `slots`, and
  `Buffs::has` and `types` return `Result<_, WorldError>` (#1295).
- **Breaking:** `container_rule` takes a rule that answers anything
  `Into<Verdict>` (#1295).
- **Breaking:** the errors are `RunBatchError`, `RunOpError` and
  `SetItemDataError` (#1295).
- The slot reads walk an inventory's links through one shared walk, which
  the loader's readers call too; it reads past an empty link instead of
  stopping at it (#1287).
- Effects, drops, notifies and pickup messages return
  `WorldError::BadArgs` for a malformed argument instead of
  `WorldError::Refused`, and a drop of an item the game does not know
  does too (#1306).
- Needs Rust 1.100 (#1122).

### Fixed

- `Effects::teleport_player_to` answers `WorldError::Unavailable` instead of
  `WorldError::Gone` on a game build that does not reflect
  `CurrentTransform`, when both players are connected.
- `Effects::npc_command`, `Effects::ping` and `Effects::notify` refuse a position not finite
  or at 2^31 metres or more on an axis with `WorldError::Refused`, before
  they raise the event; `spawn`, `drop_items` and `teleport` name the same
  refusal.
- `Effects::teleport`, `teleport_player` and `teleport_player_to` answer
  `WorldError::OutsideWorld` for a target past the box the world's scene
  keeps players in, and `WorldError::NotLoaded` in the first moments of a
  game, while the loader reads that box (#1299).

## [1.0.0-alpha.17] - 2026-11-15

### Added

- `ItemInfo::placed_entity_template` names the template a player places
  from an item, `None` for one that places nothing (#1118).

### Changed

- Damage amounts follow the running game's damage types; survivor lookups
  and survivor status menus chain across mods in load order (#1106).

## [1.0.0-alpha.16] - 2026-11-15

### Changed

- The check of an inventory request lives once here, for the loader and the
  fake host (#1083).
- Item and entity data map the loader's statuses through the shared status
  rule (#1083).

## [1.0.0-alpha.15] - 2026-11-14

### Added

- The inventory domain's `Bound` implementations, beside their types
  (#1053).
- The crate: the inventory domain, cut out of `enshwick-core` (#1052).
- `__load`, the method traits of each module that core's `Load` forwards
  to, and `__internal`, what core calls here and a mod must not (#1052).

### Changed

- `Effects::drop_items` no longer holds the first drop's server frame:
  the loader reads the pickup as the server starts, before its world
  loads, and a drop before that read ends waits for the rest of it (#1064).

### Removed

- **Breaking:** the hidden `__internal::knows_item`, now in
  `enshwick-content` (#1056).

