# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `Load::add_buff` adds a buff type of a mod's own on both sides and returns
  its `BuffTypeId`; Luau `enshwick.buffs.add_buff()`. Unstable (#1153).
- `Load::add_container` and `Load::container_rule`, the containers a mod adds
  and which stacks containers take, and `Batch::hide_in_ui` and
  `Inventories::show_pickup` for the game's pickup message, all with the `unstable` feature.
- The `typed` feature turns on the game's key bindings of `input`.
- `Load::on_notify`, and `enshwick.sound.on_notify` in Luau.
- With the `typed` feature, `Load::add_quest` starts counting the
  objectives of the quest's steps.
- `Load::remove_quest` and, with the `unstable` feature,
  `Load::change_journal_page` and `Load::remove_journal_page`, with their
  Luau mirrors in `enshwick.content`.
- `Load::add_item_set` adds an item set to the journal's collections with
  its two queries and a pay row the game pays once;
  `Load::change_item_set` and `Load::remove_item_set` change and remove a
  vanilla set with its pay row; with their Luau mirrors.
- `Load::add_knowledge_rule` adds a rule to the game's trigger list,
  `Load::knowledge_rules` reads the game's, and
  `Load::change_knowledge_rule` and `Load::remove_knowledge_rule` change
  one and turn one off in its place; with their Luau mirrors.
- `Load::add_query` adds a query to the game's query database, which the
  game evaluates as its own, and `Load::game_query` finds one of the
  game's queries by name; with their Luau mirrors.
- `Load::on_quest_reward`, and `enshwick.quests.on_quest_reward` in Luau.
- With `unstable`, Luau's `enshwick.sound` namespace holds `play`,
  `stop_all` and `play_for` beside its start-time functions.
- `Load::add_voiceover`, `Load::change_voiceover` and `Load::add_music`,
  and the same in Luau's `enshwick.sound`.
- `Load::replace_sound`, and `enshwick.sound.replace` in Luau.
- `Load::add_terrain_material` adds a terrain material of a mod's own and
  returns its voxel id for the run; Luau
  `enshwick.terrain.add_terrain_material()` (#1131).
- `Load::extend_item_tooltip`, and `enshwick.ui.extend_item_tooltip` in
  Luau.
- `Load::prompt` and its Luau part in `interactions` (unstable).
- A test that every script description reads in a language other than
  Luau: plain identifiers, one shape per type name, and no function handed
  to a script (#1124).
- `damage::causes_off` in the Luau namespace `damage` (#1181).

### Changed

- Doc examples build entities with `Entity::from_raw`, never the hidden
  `Entity::from_engine` (#1300).
- **Breaking:** the `Load` filters take answers `Into<Verdict>`, and the
  `Load` methods behind the `typed` feature say that they are unstable
  (#1295).
- `Load::add_sound` returns `AddedSound`. Breaking.
- The loader reaches the shared walk of an inventory's links through the
  hidden support module (#1287).
- `Load::rename_content` says to declare each content id renamed to first;
  the Luau definitions follow.
- `Load::serve`'s builder writes into its `Output` (#1124).
- The `Load::remove_quest` docs say a removal is refused while another mod's quest asks for the quest or one of its steps through a game query (#1262).
- The docs of `Load::rekey_item` state that every mod's re-keys apply at
  once, each from the data its new item has before any re-key, in place of
  the limit on rings of items (#1236).
- Needs Rust 1.100 (#1122).
- `Load::extend_screen` and `Load::extend_screen_for` take an `Edge` or a
  `PanelPlacement`, and their Luau forms a placement table. Unstable.
- `Load::add_terrain_material` and `Load::change_items` need the `unstable`
  feature, with their Luau entries. Breaking (#1181).
- `Load::on_waypoint` documents the loader's watcher: it fails only after
  `init` or before the map is reachable (#1187).

### Removed

- `fake` no longer names `enshwick-knowledge/fake`, which is gone (#1296).

### Fixed

- The rustdoc of `Load::remove_quest` names every kind of entry that holds a removal.

## [1.0.0-alpha.17] - 2026-11-15

### Changed

- `Load`'s forwarders follow the host entries of ABI 12.0, each taking the
  mod handle and answering a status (#1106).

## [1.0.0-alpha.16] - 2026-11-15

### Added

- `Load::on_join` and its Luau mirror `enshwick.world.on_join` (#1100).

### Changed

- The rules the loader and the fake host refuse a mod's requests by include
  the inventory request check and the terrain edit check (#1083).
- The base's `peer` module is reachable at its path for the API's own
  crates and the fake host (#1094).

## [1.0.0-alpha.15] - 2026-11-14

### Added

- `Load::on_every_client_raw_game_event` (#1081).
- Expose `Load::on_client_raw_game_event` for one named client-world event type (#1078).

### Changed

- `Load::on_client_raw_game_event` needs the `unstable` feature and never
  runs its handler on a dedicated server, where it answers without an error
  (#1081).
- Each loader layer registers its modules in one list, which the start,
  the server step, a player's join and leave and the feature table walk in
  the order of `domains.toml`; the `[loader]` joins name `parts` in place
  of `table_ids`, and 19 edges up the layers are gone (#1058).
- `domains.toml` cuts the loader by the same domains: its `[loader]` table
  puts each loader module in a layer, the engine below the domains, and
  `cargo xtask check` refuses a new edge up the layers (#1057).
- The ui domain left for `enshwick-ui` (`ui`, `sound`) and the packs
  domain for `enshwick-packs`, so the crate holds only `Load` with its
  forwarders, `declare_mod!`'s support and the script binding's namespace
  lists. `Load` forwards their methods there, their script-only methods
  from `load/<module>/script.rs`; the fake's marker limit and screen names
  come from `enshwick-ui`'s hidden `__fake`; `hound`, `rustc-hash`,
  `schemars`, `serde_json` and `thiserror` are no longer dependencies
  (#1055).
- **Breaking:** the hidden `packs::declared_settings` takes
  `&impl Loading` (#1055).
- The actions domain left for `enshwick-actions`: `actions`, `chat`,
  `commands`, `console`, `controls`, `input`, `interactions` and `vetoes`.
  `Load` forwards their methods there, their script-only methods from
  `load/<module>/script.rs`, and the fake's action target conversions come
  from the crate's own hidden `__fake`; `bytemuck` is no longer a
  dependency (#1054).
- The knowledge domain left for `enshwick-knowledge`: `knowledge`,
  `progress`, `quests` and `rewards`. `Load` forwards their methods there,
  their script-only methods from `load/<module>/script.rs`, and `packs`
  replaces a pack's rewards through the domain's hidden `__internal`
  (#1053).
- `Bound` moved down to `enshwick-base`, and the base, content, world and
  inventory domains keep their `Bound` implementations in their own crates;
  `script/namespaces/` keeps only the namespace lists and core's own
  implementations (#1053).
- The inventory domain left for `enshwick-inventory`: `inventory`,
  `items`, `item_data`, `entity_data`, `affixes`, `stats`, `damage`,
  `effects`, `survivors` and `loot`. `Load` forwards their methods there;
  their script namespaces and `Bound` implementations stay here, and
  `actions` and `packs` reach the domain's private parts through its hidden
  `__internal` (#1052).
- The world domain left for `enshwick-world`: `World` with its methods,
  `world`, `map`, `altars`, `buffs`, `daytime`, `game_settings`, `terrain`,
  `voxels`, `weather`, `WorldError` and the typed handles. `Load` forwards
  their methods there; `limit_altar_level` and `on_fog_uncovered` keep
  their bodies here, since they join the world with crafting vetoes and
  the interface's frames, and the domains above reach the world's private
  parts through its hidden `__internal` (#1050).
- The content domain left for `enshwick-content`: `content`, `rates`, the
  shape samples of the generated typed items, and `KnowledgeType` and
  `Scope`, which `knowledge` re-exports. `Load` forwards its content
  methods there through the crate's method traits; the typed handles stay
  here, in the world domain, and the domain map lists no edge up its
  order (#1049).
- The base left for `enshwick-base`. `Load` holds its handle and forwards
  its methods there with `#[forward(base)]`, keeping their docs, examples
  and `#[script]`; the base's `Bound` implementations and namespace list
  stay here, in `script/namespaces/base.rs` (#1046).
- `domains.toml` names each peeled domain's crate, and `cargo xtask check`
  refuses one that depends on a crate above it (#1046).
- The rate rule `may_declare_rate` lives in `rates` (#1046).
- `domains.toml` puts each module in a domain, lowest first, and
  `cargo xtask check` refuses a module that names a domain above its own
  (#1044).
- Each domain turns its own errors into `Off` and keeps its state on
  `Load` in a typed slot, so `Load` names no domain (#1044).
- The script namespaces are one list per domain, joined in the domain
  order (#1044).
- `ResourceType` lives here in the content domain, and `EngineFacts` in the
  base below it (#1044).

### Fixed

- A data pack of side both gets a `Load` that declares what players' games
  read (#1067).
- A mod's init and ready, a data pack's init and a state dropped after a
  second init catch a panic through `host::caught` and `host::guard`, so a
  panic whose payload panics again on drop no longer reaches the game
  (#1075).
- A data pack's init panic drops its payload while the pack still runs, so a
  second panic there logs as the pack (#1075).

