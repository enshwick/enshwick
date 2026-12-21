# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `props::PropId::new` names a prop type by its item and template (#1295).
- With the `typed` feature, `QuestStep::objectives` lists what the journal
  counts on a step (`Objective`: collect, kill, craft, build, reach and
  custom), each on a counter the step's `progress` shows.
- `QuestChange` sets every journal field of a vanilla quest: its title,
  source, kind, main mark, priority, tutorial mark and document, beside its
  rewards and who it unlocks for.
- `StepEdit` changes, inserts, removes and moves a vanilla quest's steps in
  order; an inserted step takes an entry id no other entry holds.
  `StepChange` sets every field of a step: title, text, queries, progress,
  map marker, voiceover, icon and level.
- `Load::remove_quest` removes a vanilla quest, refused when the journal
  builds while a step of another mod's quest asks for its id itself.
- With the `unstable` feature, `Load::change_journal_page` (`PageChange`)
  and `Load::remove_journal_page` change and remove a vanilla lore page.
- `QuestStep::marker` points the journal's "show on map" at a map marker,
  and `QuestStep::voiceover` plays a voiceover; `NewQuest` takes
  `priority`, `tutorial` and `document`.
- `content::journal::EntryId` names a journal entry.
- `NewItemSet`, `ItemSetEntry`, `ItemSetHint`, `ItemSetChange`,
  `ItemSetCategory` and `ItemSetId` describe the journal's item sets, and
  `journal::item_set_category` names the game's 20 categories: an entry is done on its
  item's pickup flag unless it names a query, and a set completes on an
  all-of query of its entries and shows on an any-of one.
- `NewQuery` and `QueryForm` describe a query of a mod's own for the game's
  query database: parts joined by all, any or one of two, inverted when it
  asks.
- The knowledge each game query reads, the queries it names included, for the loader's quest events.

### Changed

- `content::icons::ready`, `Room`, `Blob::over_with_room` and
  `Blob::reading` are reachable from the other internal crates, so a buff
  type names its icon only on a client that shows served icons and the buff
  collection builds in place (#1153).
- Its errors derive `script::ErrorKind`, so a script reads the same kinds
  without the error's `Debug` text (#1300).
- The content helpers build into an output passed as their last argument,
  `Blob` edits in a `Vec<u8>` or, through `Blob::over`, in a served
  resource's `Output`, and `Blob::grow_array` moves an array in place
  (#1130).
- **Breaking:** option structs and records are `#[non_exhaustive]`, the
  engine layouts leave the stable surface, `ItemSetCategory::ALL` is
  `&'static [Self]` and `changes::SetFieldError` names its error (#1295).
- `list_item`, `clone_item`, `add_recipe_to`, `derive_recipes_in` and both
  `list_workshop` helpers reserve the build's final length before they copy
  the base; `list_recipes` and `move_recipes` hand over their build in one
  reserve (#1136).
- `QuestStep::shown_when` and `done_when` are optional. A step without
  `done_when` gets a bool of the loader's, and one without `shown_when`
  shows once the step before it is done, so `Load::add_quest` gives a mod
  quest knowledge that `Quests` moves on exactly. `QuestStep::new` takes the
  two queries as before, and `QuestStep::owned` leaves both to the loader.
- `QuestStep` and `NewQuest` are no longer `Eq`, since an objective holds a
  place in metres.
- Breaking: `QuestChange::steps` is a list of `StepEdit`; a step change is
  `StepEdit::Change(StepChange { step, .. })`, and `StepChange` has a field
  for every part of a step.
- Breaking: `StepChange` is no longer `Copy`, since it holds a list of
  progress queries, and `QuestChange` is no longer `Eq`, since an inserted
  step is not.
- Breaking: `KnowledgeTest::Fails` is gone, and `KnowledgeQuery::not` of a
  game query is `None`. The game reads a game query's answer alone and no
  compare, so a step written as `Fails` held where the query held.
- A raw change's item selection is read through `DataSelect::selects_items`,
  which replaces the content crate's own copy of that rule (#1190).
- `Field::MaxStackSize` and `Field::Slots` compile only with the `unstable`
  feature, so the API reference marks them unstable. A mod without the
  feature no longer builds a change of them that the loader then refuses.
  Breaking.
- The `Renames` examples declare the content id renamed to before
  `Load::rename_content`, which the loader now requires.
- The platform's console finds a vanilla item's debug name and a vanilla
  template's name in any case when one item or template has it; a name
  several share lists all of their GUIDs (#1134).
- The content builders and their examples end with `out.copy_from` in the
  served resource's `Output` (#1124).
- Needs Rust 1.100 (#1122).
- A quest's step and counter part names are kept once each for the
  process (#1296).
- Item selections need the `unstable` feature: `Items`, `ItemTraits`,
  `ItemsChange`, `Target::Items`, `Field::selectable` and
  `ValueError::NotSelectable`. Breaking (#1181).
- Every field's value rules live in one table, which the fake host also
  reads for a raw change of the fields a build without `unstable` cannot
  name (#1181).
- The growing content helpers size a served build from their own edits:
  one measuring pass of the same edits reserves the final length, so each
  build still takes one loan. `Room` and `Blob::over_with_room` are gone
  (#1187).

### Fixed

- A game query of the game's journal reads as `KnowledgeTest::Holds`
  whatever its compare. Every one of them compares with 0, which read as
  `Fails` before, and `KnowledgeQuery::game` writes the same form.
- A quest removal is held by another mod's step in a vanilla quest, lore page entry or item set that asks for the quest, told from the game's own by the archive's journal.
- A quest removal follows each step's game query into the query database the game serves, mods' queries in, and refuses while one reads the quest or one of its steps; it reads the database only when another mod's step asks through a game query, and keeps the quest when the database does not read (#1262).
- The knowledge a game query reads joins its world and player twins, which share its id (#1262).
- `rekey_item` registers its patch as a re-key, so re-keys in a ring of
  three or more items rotate (#1236).

## [1.0.0-alpha.17] - 2026-11-15

### Changed

- Content GUIDs are `Guid`; a resource patch writes its output into a buffer
  from `resource_buffer`; `crafting_prop` takes no engine facts;
  `vanilla::templates` lists the game's templates with their names (#1106).

## [1.0.0-alpha.16] - 2026-11-15

### Changed

- The docs of `id!` link the book's page on how ids are namespaced.
- The docs of `content::rebuild` name `Status::BUILDING`, the answer to a patch that rebuilds its own key.

## [1.0.0-alpha.15] - 2026-11-14

### Added

- The hidden `__internal::item_data` and `__internal::knows_item`, the
  loader's item lookup, moved here from `enshwick-inventory` so the
  domains above reach it without depending on inventory (#1056).
- The content domain's `Bound` implementations, beside their types (#1053).
- The crate: the content domain, cut out of `enshwick-core` (#1049).
- `__load`, the method traits of each module that core's `Load` forwards
  to, and `__fake`, what the fake loader and core's tests read here
  (#1049).
- `content::content_id` names a mod's content by its exact GUID, and
  `Vanilla::item_name` a vanilla item by its debug name from the item
  registry; `Vanilla::name_tag` is public. Luau
  `enshwick.content.content_id`, `item_name` and `name_tag` (#1068).

### Changed

- A change or rate players' games read is refused as "only a mod or pack
  of side both declares it" (#1067).

