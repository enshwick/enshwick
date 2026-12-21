# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- With the `typed` feature, `Quests::start`, `advance`, `complete`, `reset`
  and `step` move a quest on for a `Holder`, a player or the world: each
  grants or revokes exactly the knowledge the steps test, once per entry in
  a call, and refuses with `MoveQuestError::Unwritable` a step that only a
  game query moves.
- With the `typed` feature, a quest step's objectives are counted on the
  events the mod already gets: pickups, kills, crafts, placed items,
  positions once a second and `Quests::signal` for custom ones, with one
  subscription per kind of event and one table lookup per event.
- The Luau mirror: `enshwick.quests.start`, `advance`, `complete`, `reset`,
  `step` and `signal`, with a holder of `"World"` or `{ Player = player }`.
- `Quests::item_sets` reads every item set of the journal, mods' included,
  as `ItemSetInfo` with its entries, hints, queries, experience, recipes
  and the bool of its pay row.
- `NewRule`, `RuleGrant`, `RuleChange`, `RuleId` and `RuleInfo` describe
  knowledge rules in the game's trigger list: while a query holds, the
  game grants bools and flags.
- `quests::QuestPayment` and `quests::QuestPay`, the payment a quest reward filter sees and answers.
- `Knowledge::set`, `Knowledge::set_world` and `KnowledgeNotice`.

### Changed

- Its errors derive `script::ErrorKind`, so a script reads the same kinds
  without the error's `Debug` text (#1300).
- Doc examples build entities with `Entity::from_raw`, never the hidden
  `Entity::from_engine` (#1300).
- **Breaking:** `on_skill` takes a handler that answers anything
  `Into<Verdict>` (#1295).
- **Breaking:** `Knowledge::grant_account` and `revoke_account` take a
  `PlayerRef`, and `quests::Holder::Player` holds one; `Holder::player`
  builds it (#1295).
- `rewards::Action::Craft` and quest objectives credit a craft by one rule,
  with one step clock per mod.
- `quests::EntryId` is `content::journal::EntryId`, re-exported at its old
  path.
- `rewards::Action::Quest` takes a quest id, and `rewards::Action::AnyQuest` follows every quest.
- Grants, revokes and sets of an id the game does not know, a value that
  does not fit its kind or a bit it does not expect return
  `WorldError::BadArgs` instead of `WorldError::Refused` (#1306).
- Needs Rust 1.100 (#1122).

### Removed

- The `fake` feature, which turned on nothing (#1296).

### Fixed

- `Quests::state` and `Quests::world_state` take the game's answer for a
  step of the game's journal that asks a game query; before, they gave
  the opposite.

## [1.0.0-alpha.17] - 2026-11-15

### Changed

- Granting and revoking knowledge go through one `change_knowledge` with a
  `KnowledgeChange` (#1106).

## [1.0.0-alpha.16] - 2026-11-15

## [1.0.0-alpha.15] - 2026-11-14

### Added

- The crate: the knowledge domain, cut out of `enshwick-core`, with its
  `Bound` implementations (#1053).
- `__load`, the method traits of each module that core's `Load` forwards
  to, and `__internal`, what core calls here and a mod must not (#1053).

### Changed

- `enshwick-inventory` is a dependency only with `unstable`, which the
  rewards need, and `enshwick-typed` only of the tests (#1056).

