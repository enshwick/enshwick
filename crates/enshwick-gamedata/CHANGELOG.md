# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- The catalogue answers the ids of `keen::BuffTypeCollectionResource`, its
  `BuffTypeMap` and `StaticHashMapEntry`, the fields of `keen::BuffType`, and
  `ImpactProgramReference` and `OnTimeoutHelper` (#1153).
- Engine routes for the inventory's put of one stack into one slot
  (`inventory.put_slot`) and the transaction's owner index
  (`inventory.txn_owners`), on every kept build.
- Routes find the client's runtime key bindings on every kept client:
  `input.bindings`, `input.binding_size`, `input.binding_first`,
  `input.binding_second`, `input.binding_mask`, `input.binding_modifiers`,
  `input.modifier_size`, `input.modifier_items` and `input.modifier_count`.
- The catalogue answers the ids of `keen::ecs::NotifyEvent`, its `ecs::Offset` turn, `NotifyEventType` and `SoundVolumeHint`.
- The route `knowledge.quest_pay` to the game's quest payment, on the server and the client.
- Engine routes for the client sound system's start, stop, volume,
  position and playing calls, and the reads from the interface's context
  to its sound system and scenes, on every kept client; the catalogue
  answers the ids of `keen::SoundSceneType`'s `Music`, `Ui` and `Game`.
  The catalogue answers the ids of `keen::VoiceoverResource`,
  `keen::Voiceover`, `keen::AmbientSfxCollectionResource` and
  `keen::AmbientEnvironment`.
- Engine routes for the Character screen's nine attribute row builders, the
  row push they share and the row size, on every kept client.
- Engine routes for the item slot widget, its data's init and click flag, the
  local player's item table, and the item viewer's two sites after its last
  row with its layout, item and item entity, on every kept client.
- An engine route for the fall system's branch past its death record, on
  the kept server and client builds.
- Catalogue facts for the local player's replicated attributes, slot
  selection and camera, and for the crafting, item transfer, equipment and
  item requests of the player's input.
- The engine route of `ui.post_chat`, the chat window's poster of the
  player's line, on every kept client.
- The anchor pattern of `ui.post_quit`, the interface's poster of the
  quit command, which matches once on every kept client.
- The engine route of the game's label of a game action, and anchors of the way from the interface state to the main menu's selected character.
- Facts of the client input's waypoint request and anchors of the main menu's character, world, session and play posters.
- The catalogue resolves `SlotSelection.equipment` and its
  `EquipmentSlotData`, and the type `InventorySlotId`.
- An anchored pattern for the text field's take of its caller's text, with the compatibility reports of the kept builds.
- Anchor patterns for the interface's posters of the menu's join, password, start of play and back commands, on every kept client.
- Engine routes for the interaction prompt's site in `player_ui` and the
  system's context there, catalogue facts for the prompt overrides and the
  actor sequences, with the compatibility reports of the kept builds.
- An `extent` take: how far the function an `in` shape lies in writes the
  object it is handed, the end of its highest store off the stack.
- Engine routes for the item slot widget's answer bytes and extent, its
  stack record's count and size, and the extent its slot data init writes
  (`ui.item_slot_*`), on every kept client.
- Engine routes for the result record of the inventory's put of one stack
  into one slot (`inventory.put_out_error`, `inventory.put_out_placed`,
  `inventory.put_out_left`), on every kept build.
- Engine routes for the first text each Character screen row builder reads
  (`ui.attribute_rows_<group>_text`) and the reflected text that opens each
  group (`ui.attribute_text_<group>`), and for the row and row list fields
  the game reads (`ui.attribute_row_*`, `ui.attribute_list_*`), on every
  kept client.
- The route `ui.node_laid_height` finds where a client UI node keeps the
  height it was laid out at, on every kept client build (#1192).
- `SteamBuild::installed` reads the Steam build of a game folder from the
  appmanifest Steam or SteamCMD keeps for it, and `Side::steam_app` names
  each side's Steam app.
- `Catalogue::snapshot_for` writes a snapshot whose first type records its
  build's Steam build in a key older readers skip, and
  `snapshot_steam_build` reads it back.
- The route `net.session_state` finds the online provider's state with a
  session, which its join passes to its state transition, on every kept
  client build.
- The route `net.no_session_state` finds the online provider's state with no
  session, which its leave passes to its state transition, on every kept
  client build.
- Catalogue rows for the respawn point: the spawn point target, `PlayerSpawnPoint` and its kinds, a base's GUID, a scene's id and `PlayerSpawnInfoChangeEvent`.
- A shape gap, `... n` between two steps, lets up to `n` instructions lie
  between them, at most two gaps a shape. A skipped instruction never
  branches and never writes a register the steps before it hold, and when
  a gap skips any, no direct branch of the function lands on one it skips
  or on the step after it.
- Shape holes `?1` to `?9`: one register bound across a shape's steps, as
  an operand or a memory base, in any width.
- A shape's `{id}` names a constant entry's value too, such as a reflected
  field offset, as a displacement (`[?+{id}]`) or an immediate.
- A `callees` route: among the functions a function calls directly, the one
  whose code the shape matches.
- Engine routes for a Character screen row's grid cell
  (`ui.attribute_row_cell`, `ui.attribute_row_cell_second`) and the byte
  the submenu's empty row holds 1 in (`ui.attribute_row_hovered_flag`), on
  every kept client.
- `Archive::uncut_len` gives a resource's whole length from the length the
  game's own map gives it.
- Routes find the keys the client's modal windows let through on every kept
  client: `ui.pass_refresh`, `ui.pass_bindings`, `ui.pass_set`,
  `ui.pass_holder`, `ui.pass_on`, `ui.pass_keys`, `ui.pass_count` and
  `ui.pass_key_size`.
- The `archive_decode` bench times reading the client's voxel worlds and
  building each again from its base.
- The route `net.provider_transition` finds the online provider's state
  transition, which ends its join, its leave and every online error, on
  every kept client build.
- A shape's `?o` memory base: any register but RSP, RBP and RIP, so a
  local read at the same displacement cannot match (`[?o+*]`).
- `callers` and `callees` routes may list several functions: each one found
  is looked through on its own, a match the row's `check` refuses counts
  as none, two matches find nothing, and every one that finds something
  must find the same.
- `Catalogue::all` reads every reflected type of a build, with no roles.
- `Catalogue::covered` keeps the types a `Relevance` rule gives a role and
  the types they reach.
- `Relevance` reads a `relevant.toml` rule; `Relevance::committed` is this
  crate's own rule, and `RELEVANCE` names its path in the repository.
- `SNAPSHOTS` names the snapshot folder of the game data folder.
- An engine route for the item slot's navigation flag
  (`ui.item_slot_focusable`), which adds a slot to its window's navigation
  and has its look follow the focus and the cursor, on every kept client.
- Engine routes for the player input's target selection and buttons, with
  the compatibility reports of the kept builds.
- Engine routes for the crafting menus' recipe question, the cursor's screen
  question, the slider's own value text and the text field's typing start,
  with the compatibility reports of the kept builds.
- Routes for the node map lookup the interface binds actions through
  (`ui.node_find`, `ui.context_nodes`), the slot widget's pointer test
  (`ui.item_slot_pointer`) and whether the gamepad drives the interface
  (`ui.context_input`, `ui.input_navigating`), on every kept client.

### Changed

- Builds the engine layouts through their hidden constructors (#1295).
- A type is a resource when its name ends in `Resource` or `ResourceDb`,
  so the typed API covers the game's knowledge query database.
- The catalogue resolves `InventoryActionType::Destroy` and no longer the
  local player's item action.
- The compatibility reports of the kept builds hold the new routes.
- `newest_snapshot` returns a `NewestSnapshot` and ranks snapshots of
  builds without a kept table by the Steam build they record, not by file
  write time; a snapshot that records none ranks below every one that
  does, by write time among its like, and is listed as unranked.
- `snapshot_build` takes the Steam build the snapshot records and names it.
- The inventory put's result routes (`inventory.put_out_*`) match only
  where the three stores go through one base register.
- The Character screen's row builders (`ui.attribute_rows_<group>`) are the
  callee of the submenu that reads the reflected text of their own group,
  no longer the n-th call.
- The compatibility reports of the kept builds hold the changed routes.
- Needs Rust 1.100 (#1122).
- The Character screen's row builders (`ui.attribute_rows_<group>`) match
  their group's text read only through a register off the stack.
- The row push (`ui.attribute_row_push`) is found among the callees of
  every group's builder, no longer only in the Main group's builder, so no
  group's rows depend on another group's route.
- The compatibility reports of the kept builds hold the changed routes.
- `reflect::fnv1a32` is the API's one FNV-1a, re-exported (#1296).
- Tests that need the game's files are ignored by default (#1296).
- A build's snapshot keeps every reflected type in `reflection/` of the game
  data folder, so one snapshot serves every rule. Each tree's tests apply
  their own `relevant.toml` to it, and a snapshot written in one tree no
  longer changes the test results of another.
- The compatibility reports of the kept builds hold the new route.
- `ui.item_slot_hovered` is `ui.item_slot_focused`: the byte follows the
  focus, not the cursor.

### Removed

- The routes of each builder's first text read
  (`ui.attribute_rows_<group>_text`), of the breakdown flag
  (`ui.attribute_row_breakdown_set`, `ui.attribute_row_breakdown_row`) and
  of the row list's count (`ui.attribute_list_filled`).
- The engine route for a slider's own value text, which the loader no
  longer writes.

### Fixed

- Engine routes find every entry the loader uses on the client of game
  version 1326332, which reorders and inlines the code around the inventory
  transfer, base, building, chat, weather, map marker, survivor status,
  recipe menu, item slot, attribute row, text field, navigation and widget
  entries.
- `map.list` and `survivors.ui_map_values` follow the client's grown game
  context instead of keeping the previous build's offsets.
- The main menu's command posters for joining, passwords, sessions, worlds
  and play follow the client's renumbered commands, so a renumbered kind
  no longer posts another command.
- The menu action constructor is found by its code pattern, since the
  client inlines it into every routed caller.
- Resolve the current dedicated server's engine entries through new server route shapes. Older server builds lose some entries, such as base, building zone and weather page reads; only the current server build is supported.
- The kept-build route test knows where the quest pay route
  (`knowledge.quest_pay`) lands on the three older kept servers, so it
  passes on every kept executable.
- The route `net.provider_transition` finds the provider's state transition
  through its leave, which names no state, so it no longer holds only while
  the session's state is 2.
- A stable release finds newer releases through GitHub's latest release, so a
  tag whose release is not published yet is never offered (#1293).
- The route `net.session_state` skips its join's epilogue, so it no longer
  depends on how many registers the join restores before its tail jump.
- A shape's `{id}` for a constant route stands for that route's value or
  the table's constant, never for a symbol of the same name.
- `Archive::resource` reads a resource whole when the archive map stores its
  length cut to its low 24 bits. The map keeps only those bits, so the
  44.66 MB client `VoxelTemperatureResource` part read as its first 11.1 MB.
- A store through a 32-bit stack or frame address no longer counts toward
  how far a function writes the object it is handed (`take = "extent"`).

## [1.0.0-alpha.17] - 2026-11-15

### Added

- `signature`: the release signature of Enshwick's own files, which
  release CI makes with `sign` and the loader checks with `verify` (#1106).
- `releases::stated` gives the version a build states: the release's own,
  or for a development build of a commit the release with `+dev.<commit>`,
  which keeps the release's precedence and channel; `releases::version_line`
  names the ABI version beside it (#1114).
- Routes find the client's input builder (`input.client_build`), its stick
  and look fields, `toggleHudScreen` (`ui.toggle_hud_screen`), the in-game
  menu's tab index (`ui.menu_tab`), the recipe directory column
  (`ui.recipe_directory`) and the recipe browser's highlighted recipe and
  select slot on every kept client build, with checks on the functions'
  first instructions (#1114).
- A route finds the input mapping's blocked byte (`input.blocked`), which
  the client's input builder checks first, on every kept client build
  (#1118).

### Changed

- The compatibility reports count the 8 new routed entries (#1114).
- The compatibility reports count the new routed entry (#1118).

## [1.0.0-alpha.16] - 2026-11-15

### Added

- Routes find the session's join message handler (`session.join_game`), its
  reply send (`session.join_reply`), its machine lookup
  (`session.find_machine`), the join message's account list, the
  banned reply's flags and the session's peer slots on every kept server and
  client build, with checks on the three functions' first instructions
  (#1100).

### Changed

- Each compatibility report records the day `cargo xtask compat` checked its build (`checked`).
- The compatibility reports count the 17 new routed entries (#1100).
- The compatibility reports carry new seals: the report tool now reads the lock file through the check tool's shared reader. Their findings are unchanged.

### Fixed

- The route check covers `server.application` and `server.exit_reason` on
  the older kept server builds too (#1103).

## [1.0.0-alpha.15] - 2026-11-14

### Added

- Routes for the client's row frame (`ui.row`), its separator line
  (`ui.separator`, with where it reads its margin, height and offset) and
  the text field's look (`ui.text_field_look`), found on every kept client
  build; the compatibility reports list them (#1023).
- The engine route `server.console_handler`, the routine the dedicated
  server hands `SetConsoleCtrlHandler`, with `server.application` and
  `server.exit_reason`, which it reads, on every kept server build (#1068).
- A route for the word a button's frame reads its kind from
  (`ui.button_kind`), found on every kept client build through the frame
  `ui.button` hands its config to; the compatibility reports list it
  (#1066).

### Changed

- The crate depends on `enshwick-base` and `enshwick-content` instead of
  `enshwick-core`, so it no longer builds every domain of the API (#1049).
- Depends on the internal crate `enshwick-core` instead of `enshwick`; its
  types are the same ones `enshwick` re-exports (#1043).

## [1.0.0-alpha.14] - 2026-11-09

### Added

- A route row bounds its constant with `range = [least, greatest]` and
  `align`, and a `field` route names the type its last field holds with
  `type`; every constant route and every field route of `routes.toml`
  states them, set from the values the kept builds give (#982).
- `Routed::Outside` is a constant a route took outside its range or
  alignment, which finds no entry (#982).
- `reflect::Image::with_text` reads a given copy in place of an image's
  `.text`, such as the executable's code on disk relocated to where the game
  runs, and every other section as before (#1014).
- `releases::newer` finds the newest Enshwick release on GitHub that is
  newer than a running version, by the tag prefixes of a package
  (`LOADER_TAGS`, `TOOL_TAGS`), so the loader and `cargo enshwick` share
  it (#1018).

### Changed

- Breaking: `catalogue::Fact::Offset` names the reflected type its field
  holds (`holds`), and `catalogue::constant` gives no offset for a field
  that holds another type; a route takes an address outside `.text` only
  inside `.data` or `.rdata` (#982).
- Breaking: `catalogue::Fact::Path` is `Path { steps, holds }`, naming the
  type its last field holds; a path offset counts only while each step holds
  the next type inline and the last field holds `holds`, so a step that
  became a pointer or a field that widened leaves it missing (#996).
- Each compatibility report in `reports/` records in `sealed` a digest of
  its text and of the anchors and code that decide it, and
  `cargo xtask check` fails a report whose seal no longer matches, in place
  of the gate on `anchors/` and its `Reports-unchanged` trailer (#1000).

## [1.0.0-alpha.13] - 2026-11-07

### Added

- Engine routes find the interaction prompt's title, valid byte and verb
  and the open screen's host entity in the interface's play data
  (`ui.prompt_title`, `ui.prompt_valid`, `ui.prompt_verb`,
  `ui.screen_host`), the same on every kept client build; the catalogue
  names `SelectedTargets`, `TargetInfo`, `TargetType` and
  `ClientPlayerInput` (#977).
- The archive reader and the catalogue name what a sound and its container
  hold, for added and changed sounds (#977).

- The `test` feature: `Reflection` implements `Default`, an empty
  reflection in which every lookup fails, for tests run without a game
  (#979).
- Engine routes find the entity command buffer's AddComponents and
  RemoveComponents kinds (`ecs.add_components`, `ecs.remove_components`)
  and the RemoveComponents layout (`ecs.remove_components_hashes`,
  `ecs.remove_components_size`) on every game build, the second through
  the engine's own RemoveComponents request (#961).
- `Table::anchors` reads the anchors of a side from the text of any anchors
  file (#962).
- The compatibility reports in `reports/` say what the loader finds on each
  kept build by its anchors and engine routes: the build's name in place of
  a table's, the entries the anchors and routes find, and the attribute
  slots no game archive beside the executable could read as `unread`
  (#962).
- Routes fold a record size or stride from index arithmetic (`take =
  "scale"`), match memory through any base register (`[?+*]`) and take the
  n-th of a known number of runs of a repeated shape after a unique anchor
  (`after`, `nth`, `of`).
  Twelve more constants come from the engine through them, among them
  `ecs.entity_record_size`, `weather.entry_size`, the building box offsets,
  the inventory view copies and the client's `ui.context_bundle` (#951).
- `anchors/patterns.toml` holds, per side, a pattern row without an address
  or build for each entry no route finds, read by `anchors(side)`;
  `reported` says whether a compatibility report covers a build, and
  `Resolved::lack` counts an entry no row holds as missing (#951).
- Routes read a constant from the engine's reflection (`field`, the sum of
  each listed field's offset, found only while each field holds the next
  type inline; `size`, a type's size), take a `spelled` value only where
  a step of a matched two-step or exact shape holds it, and find a
  function as the one direct caller of another whose code the shape
  matches (`callers`). Nineteen constants now come from the engine through
  them (#944).
- Routes find a function through a slot of a routed vtable (`vtable` with
  `slot`), the function the slot's pointer starts, checked by the row's
  `check`. Forty-four more entries now come from the engine: 34 through
  call sites and the functions they reach, among them the client's UI
  state size and no-op constructor, and `net.join_game` with the online
  provider's vtable and the eight join target offsets (#946).
- A table row may name a witness of its value, a second instruction that
  holds the same value (`witness`, `witness_at`, `witness_size`), or say
  why it has none (`one_witness`). A build without its own table takes such
  a value only where the witness is found once and reads the same value.
  Every embedded table has a witness for each value a pattern's operand
  reads and no route finds (#946).

### Changed

- The tables of the kept builds are the frozen record the tests compare the
  routes and anchors with; a new build gets its compatibility report and no
  table (#951).
- Breaking: the crate no longer carries the kept builds' tables or their
  typed catalogues. `kept` reads the tables from the folder `ENSH_GAMEDATA`
  names (`DATA_VAR`, `data_dir`, `tables_in`), an error when it names no
  folder; `embedded` and `typed::SNAPSHOTS` are gone, `typed::snapshot_in`
  names a snapshot in such a folder, `typed::snapshot_path` returns `None`
  without one, and `typed::RENAMES` is the rename table's path in the
  repository. The tests that compare with the tables skip without them, or
  when an executable's build has none (#980).

### Fixed

- The client table of build 26082781 pins the no-op UI constructor and the
  UI state size at the call site the engine route reaches (#946).

### Removed

- The build-table entries no code reads: the ban list rows,
  `server.ban_list_changed` and `server.config`, from every table (#944).
- The `research` anchor class, which no entry has any more (#946).

## [1.0.0-alpha.12] - 2026-11-05

### Added

- The client tables of builds 410, 426 and 520 hold `ui.hud_screen`, the
  interface's current HUD screen, and the catalogue names the player's
  digital input, its `PlayerInputType` and the HUD screen type with its
  `InGame` value (#930).
- `typed`: the covered types of a build as a `Catalogue` read from its
  reflection (the API coverage rule as data in `typed/relevant.toml`), kept
  as a JSON Lines snapshot beside the build tables; `Catalogue::files`
  writes the API crate's `typed` modules and the loader's id table, and
  `Catalogue::diff` classifies what a new build changed, taking a rename
  only on an exact layout match or from `typed/renames.toml`, whose type
  renames resolve under their old ids. `catalogue::type_name` resolves typed
  API ids (#931).
- `Reflection::registry` and `TypeInfo::to_type` hand the API's type
  registry every type with its impact name, flags, element alignment,
  internal hash and the attributes of the type and its fields;
  `Archive::keys`, `contents` and `version` list the archive, keys in the
  order their bytes lie. `reflect::Kind` is the API's `resources::Kind`,
  and `Field` is no longer `Copy` (#925).

- `Routes`, `Routed`, `Routing`, `Resolved::route`, `Resolved::routed` and
  `Reflection::systems`: engine routes find table entries in the game's own
  code through its reflected ECS systems, its debug strings and decoded
  instruction shapes, the same way on every build; `anchors/classes.toml`
  classes every table entry by how it anchors to the game (#918).
- Engine routes find a function through `calls`, an ECS system record by
  `system` alone, a shape in any routed function through `in`, and
  `called_by` over route ids; shapes match index registers, exact
  displacements and exact immediates; a taken constant takes `shift` and
  `plus`. A route's `check` is a shape the code at its symbol must start
  with, so the route stands for the symbol's table checks, and
  `Routes::checks` tells whether a route checks its symbol's code;
  `make_check`, `check_holds` and `shape_checks` make and test checks with
  one `ShapeNames`; `?r`, `?i`, `?b` and `?m` match any register,
  immediate, branch target or memory operand only.
  The route finder indexes code outside `.pdata`, and the routes find 720
  client and 499 server entries without a table row (#920).
- `Body`, `Resolved::body` and `MAX_PATTERN`: a symbol whose whole function
  the loader relies on is checked by the function's length, its moving
  4-byte fields and a hash of the rest (#710).
- `reports/` holds, for each build table, what the loader finds on its
  build: Steam build, game version, entry and route counts, the entries it
  lacks and the loader features they turn off (#922).

### Changed

- Breaking: a shape that matches twice finds nothing, and `Routes::ids`
  lists each entry once, sorted by id, without waypoints (#920).
- Breaking: `Routed::Reached` is a symbol a route reached without matching
  its code; it must start a function when it lies in the code, and
  `Resolved::route` supplies it without counting it routed, so its table's
  checks stay. A taken constant needs a two-step shape, an exact operand or
  an `{entry}`. A route that disagrees with the table stands for nothing to
  the routes that name it, and an ECS record name with two entries finds
  nothing. A start shape checks its symbol's code only over two steps and
  eight bytes; a `check` follows a `jmp` to its target and must cover eight
  bytes past it or end the function; a memory operand may name its size
  (`dword [rcx+0xb8]`). A symbol a route supplies on a carried table drops
  the table's head pattern, body and `.bytes` (#920).
- Breaking: a body row reads `body = { len, open, hash }` instead of
  `body = true` over a pattern of the whole function, and `Symbol::body`
  returns `Option<&Body>`. A body row needs a pattern that finds it: its own
  window over at most half of it, or a call to it (`rel`) (#710).
- Breaking: a table pattern spans at most 192 bytes; a longer one does not
  read (#710).
- `Table::fall_back` carries a body symbol only where its function still
  holds its body (#710).
- Breaking: `Table::restore` takes the code, its RVA and the cell reader
  `Table::fall_back` takes, and checks every entry against the code as the
  search does: the save keeps where each pattern matched, not the values,
  and a pattern that does not match there turns the save away. A save of
  the earlier format is not read and is searched again (#882).
- Breaking: `Table::carry_key` takes a range of the code it leaves out of
  the key, for bytes that change from start to start (#864).

### Removed

- Breaking: `Table::carry_key`, `CarryKey`, `Table::restore` and
  `Resolved::to_saved` are gone with the loader's saved carried table;
  `Table::fall_back` searches every time (#912).

## [1.0.0-alpha.11] - 2026-10-28

### Added

- `COMFORT_FURNITURE_ITEM_TAG` and its row in `RECIPE_KIND_TAGS`; an earlier
  row wins for an item with two kind tags (#628).

### Changed

- Breaking: the catalogue's id constants (`ITEM_ID`, `SLOT_TYPE`,
  `USED_ITEM` and the rest) are gone; `catalogue::ids` names every id once,
  as the API's engine ids do (`ids::ITEM_INFO_ID`, `ids::ITEM_SLOT_TYPE`,
  `ids::USED_ITEM`) (#636).

## [1.0.0-alpha.10] - 2026-10-28

### Added

- Catalogue facts for an item's tags (`item_info.tags`, `item_tag_weight`,
  `item_tag_weight.tag`), the Decorative item tag and
  `RECIPE_KIND_TAGS` with `recipe_kind_tags`, the kinds an item takes from
  its tags (#616).

### Changed

- `server.permission_entry_size` masks the permission table's entry count
  in its pattern, so the row carries over to a build whose table holds more
  or fewer entries (#617).

## [1.0.0-alpha.9] - 2026-10-27

### Added

- `Table::carry_key`, `Resolved::to_saved` and `Table::restore` save a
  carried table and read it back while the code and the table stay the
  same (#598).
- A constant row may name a `cell`, the symbol of the data the game keeps
  the value in; `Constant::cell` returns it (#603).
- Every table reads `skill.airborne_architect` from the cell the fly mode
  gate loads, and the client tables carry `user.interaction_kind` and
  `user.join_failed_kind` by pattern (#603).
- The catalogue names the map's marker types: `MapMarkerType`'s size,
  id and flags, the registry's type array and the `Visible` visibility
  (#607).
- The tables pin, by pattern, the map marker list and its entries in the
  client tables, the knowledge log entry's id and value, the placement
  cursor's altar flag and bit, the permission table's size, and the
  newest tables the voxel material numbering (#607).

### Changed

- `Table::fall_back` searches every pattern in one pass over the code:
  about 5 ms instead of 38 ms on a dedicated server, 7 ms instead of 84 ms
  on a client (#598).
- Breaking: `Table::fall_back` takes a reader of the `u32` the image holds
  at an RVA, for constants in cells (#603).

### Removed

- Breaking: the client tables no longer pin `net.provider_join_slot` (#603).

### Fixed

- The client 426 table pins `map.fog_destroy.bytes` as a constant, so the
  fog hook checks its bytes; `Table::parse` refuses pinned bytes among the
  symbols (#600).

## [1.0.0-alpha.8] - 2026-10-27

### Added

- `Image::relocations` lists the 64-bit addresses Windows moves when it
  maps an image away from its preferred base (#555).

## [1.0.0-alpha.7] - 2026-10-26

### Added

- The catalogue names an item's flags and `ItemCategory`, which selections
  of items read, and every member of `keen::ItemCategory` (#540).
- The tables of server 399 and client 426 pin `voxel.read_box` and
  `voxel.store` (#541).

## [1.0.0-alpha.6] - 2026-10-26

### Added

- The catalogue names the loot table types and fields that data pack loot
  changes resolve (#523).

## [1.0.0-alpha.5] - 2026-10-26

### Added

- Reads the constants of reflected enums by name, and the base type of a
  reflected struct, so the loader resolves recipe kinds, event types, damage
  types and game settings values without numbers in code (#461, #469, #494).
- Catalogue facts for game events, recipe kinds, world, inventory, loot,
  stats and game settings (#461, #465, #469, #494).

## [1.0.0-alpha.4] - 2026-10-26

### Added

- An engine catalogue that the loader and `cargo enshwick` share, resolving
  engine types, sizes and field offsets by enshwick ids from the game's
  reflection (#460).

## [1.0.0-alpha.3] - 2026-10-26

### Added

- `enshwick_gamedata::reflect`, the reflection reader that was the
  `enshwick-reflect` crate (#421).
- `Resolved::parts` tells, for each part of a program, which of its
  build table entries a game build lacks (#410).

### Fixed

- A search through a chunk goes on past an entry that panics (#396).

## [1.0.0-alpha.2] - 2026-10-26

No changes of its own. Released with `enshwick`.

## [1.0.0-alpha.1] - 2026-10-26

The first version on crates.io, with the build tables and the game-archive
reader (#347).
