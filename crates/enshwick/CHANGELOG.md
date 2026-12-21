# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. From 1.0.0 on, an
entry that breaks a mod's build or behaviour is marked **Breaking** and says
what a mod changes to build and run again.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `abi::ALPHA_MAJORS`, the ABI majors 5 to 12 of the alphas: a loader asks
  to rebuild a mod built for one of them instead of asking for a newer
  Enshwick, and no stable major takes one of them (#1282).
- `Interaction::new`, `Interaction::with_item` and `Interaction::with_position` build an interaction for a test of a filter; with the `unstable` feature, `Interaction::with_moved` and `Move::new` add the move it carries.
- `Load::add_buff` and `buffs::NewBuff` add a buff type of a mod's own: a
  copy of a vanilla type in the game's buff collection with its own name,
  description, icon, default life time, slot and flags, and `plain` to drop
  what the vanilla type runs. A mod's types are served on both sides in one
  patch with the collection's hash map rebuilt; `add_buff` refuses at init a
  server-only mod, a `like` the game lacks, an id the game has and an id the
  mod added before; Luau `enshwick.buffs.add_buff()`. Unstable (#1153).
- Fake host: `FakeHost::buffs` sets the buff collection's layout and puts a
  vanilla collection of the given types in the archive (#1153).
- The `lucky` example adds a buff type with its own icon, name and luck
  modifier, given by a control on L (#1153).
- With the `unstable` feature, `Load::add_container` adds a container type: a prop copied from a vanilla
  container whose template holds `NewContainer::slots` slots, whole rows of 8
  up to 128.
- With the `unstable` feature, `Load::container_rule` decides, stack by stack, what enters the containers
  placed from an item, a mod's own or a vanilla one: a drag, a swap, Take
  All, Deposit All or Stacks, Refill Stacks and an area deposit are all asked,
  and a refused stack stays where it was.
- With the `unstable` feature, an interaction filter's `Interaction::moved` carries what a move moves:
  its kind (`interactions::Transfer`, `Interaction::transfer`), the game's
  `InventoryActionType` and amount, the stack, both containers and both
  slots.
- With the `unstable` feature, `Batch::hide_in_ui` gives without the pickup message, and
  `Inventories::show_pickup` shows the message without a give.
- `Interaction::new` builds an ABI call with the other fields zero.
- The Luau mirror: `enshwick.inventory.add_container`,
  `enshwick.inventory.container_rule`, `enshwick.inventory.show_pickup`,
  `hide_in_ui` in a batch and `moved` in an interaction.
- ABI 12.9: `HostApi::container_rule` with `ContainerPut` and
  `ContainerRuleFn`, `HostApi::show_pickup`, `InventoryRequest::HIDE_IN_UI`,
  and the move fields of `Interaction` with its `ACTION_*` and `TRANSFER_*`
  constants.
- `script::ErrorKind` names the kind a script reads from an error; derive it
  beside `thiserror::Error` (#1300).
- `World::when_settled` runs a handler once a transaction stopped running:
  a step after it is written whole (applied, or expired meanwhile), when its
  placed props stand, or once it ended otherwise or a bound passed, with a
  `Settled` of its status and props, whose `standing` gives the prop that
  stands; Luau has
  `enshwick.world.when_settled` (#1130).
- The fake host's `expire_transactions` drops the undo data of written
  transactions, as the loader does at its memory cap (#1130).
- `Blob::over` edits a blob in a served resource's `Output`, and
  `resources::Grow` names the byte stores a blob and the content helpers
  build in (#1130).
- `world::PlayerRef` names one player by account key, by character or by a
  `Player`; `map.uncover`, `uncover_all` and `waypoint`, `World::tell`,
  `notify`, `can_build`, `respawn_point` and `set_respawn_point`,
  `Knowledge::grant_account` and `revoke_account`, and `quests::Holder` take
  it (#1295).
- `vetoes::Verdict` answers every filter: `Pass`, `Allow`, `Refuse` and
  `RefuseBecause` (#1295).
- `Entity::from_raw` builds an entity from the engine's number and refuses 0
  (#1295).
- The `console` and `services` modules, `Load::limit_altar_level` and
  `altars::set_base_limit` are stable (#1295).
- With the `typed` feature, a client mod reads the keys the player bound to
  the game's own controls with `Input::binding`, rebinds one with
  `Input::rebind` and gives it back with `Input::reset_binding`; the
  loader writes a rebind again each time the game rebuilds its bindings,
  and a rebind is its mod's own, ending when that mod gives it back or
  turns off.
  `input::Binding`, `input::BoundKey` and `input::BindingError` go with
  them, and Luau has `enshwick.input.binding`, `rebind` and
  `reset_binding`. Unstable.
- ABI 12.20: `HostApi::game_binding`, `HostApi::game_rebind` and
  `abi::GameBinding`.
- The fake host names a game action with its keys through
  `Installed::bind_game_action` and reports a mod's rebind through
  `Installed::game_rebind`.
- `Effects::notify` (unstable) raises a notifier at a place or on an entity, which every client in range plays; at most `MAX_NOTIFIES_PER_STEP` (32) per mod in one server step, entity 0 and a position that is not finite refused. `Load::on_notify` hears every notify event the server raises but its visual effects, and `game_events::NotifyEvent` every notify event. The book's sounds chapter shows both, in Rust and Luau.
- `Grow::reserve` makes room for a build's final length, so a served
  output takes one loan (#1136).
- Fake host: `Installed::is_off` tells whether the fake turned the mod off,
  and `FakeHost::refuse_tick` refuses one periodic tick subscription, as
  the loader refuses a tick it cannot list (#1136).
- With the `typed` feature, `quests::Quests` starts, advances, completes and
  resets a quest for a player or the world (`quests::Holder`), vanilla
  quests and mods' alike, on the game's own knowledge.
- With the `typed` feature, quest steps take objectives the journal counts
  (`content::journal::Objective`), and `quests::Quests::signal` counts a
  mod's own.
- `events::QuestStarted`, `events::QuestStepDone` and `events::QuestProgressed`: the loader derives them from the knowledge that quest steps test, for the game's quests and mods' quests, and a step that a game query decides is asked again for three steps after a change of the knowledge its query reads. What a player holds when they join raises nothing.
- `Load::on_quest_reward` with `quests::QuestPayment` and `quests::QuestPay`: a filter keeps, changes or refuses the experience the game pays for a quest, in the game's own payment; a refused quest pays nothing and still completes. A filter sees whether one before it refused (`allowed`); other values leave a refusal standing, and `QuestPay::Allow` pays a refused quest again. Luau has `enshwick.quests.on_quest_reward`.
- ABI 12.22: `Event::QUEST_STARTED`, `Event::QUEST_STEP_DONE`, `Event::QUEST_PROGRESSED`, `abi::QuestStepData`, `abi::QuestProgressData`, `abi::QuestPayment`, `abi::QuestRewardFilterFn` and `HostApi::quest_reward_filter`.
- `Knowledge::set` and `Knowledge::set_world` with `knowledge::KnowledgeNotice`, unstable: a mod sets a knowledge value exactly, quietly with every bit marked seen, or shown, granting what it gains the game's way. Luau has `enshwick.knowledge.set` and `enshwick.knowledge.set_world`. ABI 12.22: `HostApi::knowledge_set`, `KnowledgeChange::QUIET` and `KnowledgeChange::SHOWN`.
- `sound::play` (unstable; no client has yet been seen playing it) starts
  a sound container on a client in 2D, at a place,
  on an entity it follows or as music, from any thread, and returns a
  `SoundHandle` that stops it, fades its volume, moves it and reads its
  `SoundState`; `sound::stop_all` stops every sound of the mod. The
  client's sounds follow at most 64 entities, every mod's together; past
  that a sound on a new entity fails with `PlayFailure::FollowFull`. A mod's
  sounds end when it is turned off, and its world sounds when the
  client's world ends. Luau `enshwick.sound.play{...}` and
  `enshwick.sound.stop_all`.
- ABI 12.17: `SoundPlay`, `SoundSteer`, `SoundInfo` and the `sound_play`,
  `sound_steer` and `sound_state` host functions; `SoundPlay::in_bounds`
  and `SoundSteer::in_bounds` hold their bounds for the loader and the
  fake host alike.
- Fake host (unstable): `Installed::sounds` and `FakeSound` list the sounds a mod
  started; the next `draw_frame` starts the queued ones.
- `Load::add_voiceover` (unstable; no client has yet been heard playing
  it) adds a voiced line from one audio file
  set per voice language, with a fallback language for the slots it leaves
  empty; `Load::change_voiceover` gives a game line new recordings in some
  languages and keeps the others. `NewVoiceover`, `VoiceLine`,
  `VoiceoverId`. Luau `enshwick.sound.add_voiceover` and
  `change_voiceover`.
- `Load::add_music` (unstable; no client has yet been heard playing it)
  adds recordings and a music row of the
  client's ambience: by environment, fog, indoors, battle and time of day,
  with its volume and pause; rows of several mods add up in load order.
  `NewMusic`, `MUSIC_VOLUME`, `DAY`. Luau `enshwick.sound.add_music`.
- Data packs: `[[voiceover]]` and `[[music]]` tables in `sounds.toml`.
- `sound::play_for` (unstable; a server copy sends it, no client has yet
  been seen playing it) plays a sound container from a mod's server part on
  the clients that run Enshwick and the mod: for one player, for everyone
  or near a place, at most 32 per mod in one server step; a hosting
  client's own player hears it too. The `RemoteSound` it returns stops,
  fades and moves the sound on those clients. Luau
  `enshwick.sound.play_for`.
- ABI 12.18: `SoundAudience` and the `sound_play_for` and
  `sound_steer_for` host functions; `SoundAudience::in_bounds` and
  `SoundAudience::hears` hold the audience's rules for the loader and the
  fake host alike.
- Fake host (unstable): `Installed::sent_sounds` lists the sounds a mod sent clients
  and to whom; `Installed::hear_sound` takes one as a client does.
- `SoundChange` sets every value of a sound container, each bounded: `scene`, `has_position`, `sleep` and `sleep_randomness`, `avoid_repeating_last`, `loop_same_take`, `max_count`, `stealing_mode`, `random_position`, `mute_on_main`, `gamepad_speaker` and `gamepad_vibration`.
- `SoundChange::takes` replaces or adds a container's takes (`Takes`, `Take`), each a recording named by the new `SoundId`, in load order across mods, at most 64 per container; an unknown recording is refused at init.
- `Load::replace_sound` (unstable) plays a mod's file wherever the game plays one of its recordings; the last mod in load order wins and the log names the one it replaced.
- `Load::add_sound` reads WAV (8, 16, 24 and 32-bit, and float), FLAC, Ogg Vorbis and MP3 at 8 to 384 kHz, puts an Ogg file's channels in WAV order, trims it (`Trim`), maps its channels (`Channels`), resamples it to 48 kHz, scales it by a gain and encodes it as the game's `FramelessQOA` on background threads: inline up to `INLINE_FRAMES`, streamed past it.
- `NewSound` takes 1 to `MAX_NEW_TAKES` takes (`NewTake`), picked at random by their chances.
- A pack's `sounds.toml` takes every container value, a sound's takes, channels, gain and trim, and `[[change]]` and `[[replace]]` tables; Luau has `enshwick.sound.replace`, and `enshwick.sound.change` and `enshwick.sound.add` take the same fields.
- `Load::add_terrain_material` and `terrain::NewTerrainMaterial` add a
  terrain material of a mod's own: a copy of one of the game's, its look
  included, with its own drop item, hardness, health and flattening. Mods'
  materials take the 11 terrain ids the game leaves free, 117 to 127, in
  load order, and the twelfth is refused with its reason, as are a
  server-only mod, a GUID the game names and a hardness past `Unbreakable`;
  Luau
  `enshwick.terrain.add_terrain_material()` (#1131).
- ABI 12.2: `HostApi::terrain_material_add` with `TerrainMaterialAdd`
  (#1131).
- Fake host: added terrain materials take the free ids in order, are refused
  past them and for a material the game lacks, and `Terrain::materials`
  lists them (#1131).
- Loader: each material's palette entry, terraforming rules and effects
  entry are served on both sides, and the look of the material it copies on
  clients. `mods/enshwick/clones.toml` keeps every material with its
  fallback, and in a world loaded without the mod its ground loads as that
  fallback instead of air (#1131).
- `StatDef::in_group` and `stats::StatGroup`, with the `unstable` feature,
  show a stat kind's value for the local player as a row of a group of the
  Character screen, with its name and the description `<name>.description`
  (`stats::description_key`); the server sends each player's client the
  values of its own kinds with a group.
- Item tooltips on clients with Enshwick show a line per stat modifier of an
  item's own and of each affix it rolled, `+10% Luck`, before the lines of
  `Load::extend_item_tooltip`.
- `StatDef::hidden` shows a kind nowhere: no row and no tooltip line.
- The loader gets a mod's `src/texts.toml`, and a Luau mod's `texts.toml`,
  as the mod starts, beneath the texts it hands itself, so a stat kind's
  row and tooltip lines have its name without a call to `Load::texts`.
- An item's stat line reads through the loader's text `stat.line`, so a
  language can order the value and the name its own way.
- The `item-ui` example defines Luck in the Basics tab and the weapon affix
  Lucky that crafted weapons roll.
- ABI 12.6: `StatSpec::group` and `StatSpec::flags` with `StatSpec::GROUP_*`
  and `StatSpec::HIDDEN`.
- Luau: `group` and `hidden` in a stat definition's table and
  `enshwick.stats.description_key`.
- `Frame::item_slot`, with the `unstable` feature, draws an item slot in the
  game's style in a window or a screen panel and says whether it was clicked
  or is under the cursor; `Frame::hovered_slot` reads the slot of the game's
  own inventory screen under the cursor.
- `Load::extend_item_tooltip`, with the `unstable` feature, adds lines under
  the game's rows in the tooltip and detail panel of every item with an entity
  of its own, asked once each time the tooltip shows another item.
- ABI 12.4: `UiWidget::ITEM_SLOT` with `UiWidget::item` and `count`, the
  hovered slot in `UiFrame`, `UiTooltipItem`, `UiTooltipFn` and
  `HostApi::ui_item_tooltip`.
- The `item-ui` example mod and the book's sections on item slots and item
  tooltip lines.
- `abi::LocalInputInfo::EMPTY`, the value a local input read starts from:
  its header set, no flag and never sampled (`age_ms` is `u64::MAX`).
- ABI 12.13: `HostApi::buff_type_add` with `BuffTypeAdd` adds a buff type of
  a mod's own. The loader serves one patch of the game's buff collection
  with every mod's types.
- Build filters learn the builder's account: `Placement::account` in Rust
  and Luau, and `BuildCheck::account` appended to the ABI as minor 12.10. The
  loader copies each player's account before every server step, so a filter
  judges a player whose character changed from the next step, without a world
  read. A client's own prediction gets no account, in the fake host too.
- `input::ClientSnapshot` reads the local player's `position`, camera `look`,
  `health` and `stamina` with their maxima, and the action bar's selected
  slot on any client, a joined one included; `SnapshotPart` gains
  `Position`, `Look`, `Vitals` and `Actionbar`. ABI 12.28.
- `Input::client_slots` lists the local player's inventory slots from the
  client's own copy of the world, each a `PlayerSlot` that says whether it
  is an action bar slot; `abi::ClientSlot` and `HostApi::client_slots`.
  ABI 12.28.
- `CommandAction::Craft`, `MoveItem`, `Equip`, `TakeAll`, `DepositAll` and
  `Trash` write the game's own crafting, item transfer, equipment and item
  requests; observed once the client's copy of the inventory changes.
  `abi::ClientCommand` gains `slot`, `target_slot`, `entity` and `amount`
  and the kinds `CRAFT` to `TRASH`. ABI 12.28.
- Fake host: `set_client_slots`.
- `CommandAction::Chat` sends a line to the world's chat as the local
  player's own, on any server the client plays on, through the game's own
  chat; observed once the game's interface queue takes it.
  `abi::ClientCommand` gains the kind `CHAT` and `MAX_CHAT`. ABI 12.29.
- `CommandAction::Rebind` binds a key to a mod's control, or clears it, and
  `CommandAction::SetSetting` sets a mod's setting, each on that mod's page
  of the loader's Mods screen through the page's own paths, so the loader
  writes `mod-controls.toml` or the world's settings file as a click does;
  observed once the write is queued, and `CancelReason::ChangeRefused` when
  the page refuses the change.
- `CommandAction::Quit` quits the game from the main menu through the
  game's own quit command; observed once the interface's queue takes it.
- `abi::ClientCommand` gains the kinds `REBIND`, `SET_SETTING` and `QUIT`,
  the fields `key` and `key_slot` and the bound `MAX_SETTING`;
  `abi::ClientCommandStatus` gains the reason `CHANGE_REFUSED`. The ABI
  stays 1.0 until its release.
- `input`: `CommandAction::PressWindowItem`, `PickWindowItem` and `SetWindowText` press a button or a switch, pick an option and set a field's text in the newest window a server's mod shows this client, by the window's and the item's ids, observed once the window shows it, behind `unstable`.
- `input`: `Input::client_windows`, `ClientWindowItem` and `WindowItemKind` list the items of the windows the client holds with their ids, kinds and lines, behind `unstable`.
- `input`: `CancelReason::ItemOff` for a window command on an item the window draws off, behind `unstable`.
- `abi`: `ClientCommand` gains `item` and `text` and the kinds `WINDOW_PRESS` to `WINDOW_TEXT`; `ClientCommandStatus::ITEM_OFF`; `ClientWindowItem` and `HostApi::client_windows`; ABI 12.24.
- `input`: `ClientSnapshot::prompt_target` and `prompt_verb` name the entity the interaction prompt that shows targets and its verb, behind `unstable`.
- `input`: `ClientSnapshot::selected_character` names the character the main menu has selected, by its place in the menu's list as `CommandAction::Host` takes it, behind `unstable`.
- `abi`: `ClientSnapshot` gains `prompt_target`, `prompt_verb` and `character`, with the groups `PROMPT` and `CHARACTER` and `NO_CHARACTER`; ABI 12.26.
- `input`: `CommandAction::SetWaypoint`, `ClearWaypoint` and `Ping` set, move and clear the local player's waypoint and ping a position, behind `unstable`.
- `input`: `CommandAction::Host` hosts a world from the main menu by its place in the menu's lists, behind `unstable`.
- `input`: `CommandAction::OpenMods`, `OpenMod` and `OpenModSettings` open the Mods screen, a mod's page and its settings gear, and `ClientSnapshot::loader_screen` and `loader_screen_mod` name the page that shows, behind `unstable`.
- `input`: `CommandId::as_u64` and `name()` on `CancelReason`, `JoinFailure`, `JoinPhase` and `LoaderPage`.
- `abi`: `ClientCommand` gains `position`, `world`, `character` and `online` and the kinds `SET_WAYPOINT` to `OPEN_MOD_SETTINGS`; `ClientSnapshot` gains `loader_screen` and `loader_screen_mod`; ABI 12.23.
- `unstable`: client commands join a dedicated server from the main menu, by its `host:query_port` and a password the mod gives, and leave a world back to the main menu: `CommandAction::Join`, `CommandAction::Leave` and `input::Password`, whose `Debug` shows none of the password. The loader asks the server's query port for its Steam id and game port, hands the password to the game's own join, which keeps only a hash of it, and keeps, logs and returns none of it.
- `unstable`: `CommandStatus::phase` follows a join or leave (`JoinPhase`), and a join that ends back at the main menu is `CommandState::Failed` with the `JoinFailure` the client can tell; no two-second limit cancels a join. `ClientSnapshot::server` names the server the client joined through the loader.
- Append `ClientCommand::JOIN`, `LEAVE`, `MAX_PASSWORD` and the `password` field, `ClientCommandStatus::FAILED` with its `phase` and `failure` fields and constants, and `ClientSnapshot::server` in ABI 12.11.
- `test`: `FakeHost` takes joins and leaves as the loader does, one at a time, a join outside a world and a leave inside one, keeping the server but never the password; `FakeHost::set_command_phase` sets a join's phase and failure.
- `unstable`: client commands press a game action for 1 to 2000 ms, as its key would: `CommandAction::Press { action, hold_ms }`, Luau kind `"press"` with `action` by its game name. The loader sets the action's bit in the local player's input after the game builds it, on every step of the hold, so jump, sprint, block, the quick-use slots, an interaction (`ContextualActionTap`) and an attack (`MainhandActionTap` with `MainhandActionRelease`) act as the player's keys do, hosted and on a joined client. Several presses hold at once beside a look or a move; a mod holds one press of each action and four at most, up to eight across all mods, and one that waits two seconds for a free one is cancelled with `TimedOut`. A press ends at its hold, on a key the player presses after it started, on another screen, a new session, the game's input block, a cancel or when its mod turns off, and the bit is the game's own again in the same step.
- Append `ClientCommand::PRESS` and `ClientCommand::MAX_PRESS_MS` in ABI 12.21.
- `test`: `FakeHost` takes presses as the loader does: a `GameAction` name the host's reflected `PlayerInputType` names, one press of each action and four at most, and unavailable for an action the host lacks, whatever screen it expects.
- `DataSelect::selects_items` answers whether a data selection picks items
  (#1190).
- `Installed::held_resource` in the test API reads the bytes the game
  holds for a served resource kept for a rebuild. `Installed::show_icons`
  builds again every served resource that asked for icons before they
  showed, as the loader does.
- `Load::prompt` gives the prompt of every object placed from an item one
  of the game's verbs (`interactions::Verb`), the game's empty interaction
  in place of the object's own action, and the mod's own text in the
  verb's place on clients with Enshwick (`interactions::ObjectPrompt`;
  unstable). Luau has it as `interactions.prompt`.
- `FakeHost::prompt` reads the prompt a mod gave an item.
- ABI 12.3: `HostApi::interaction_prompt` and `abi::InteractionPrompt`.
- Loader: after its `ready: <n> of <m> mods running` line, the loader's log
  has one warning per mod that is not running, with its id, version, the
  first line of its reason and the error code, so the loader's log alone
  names every mod that did not start.
- `test::FakeHost::other_mod` names a second mod beside the mod under test, so a test calls the table as that mod.
- `test::FakeHost::without_altar_code` plays a game build without the altar code: asking for the altars and adding an altar zone filter answer `Status::UNAVAILABLE`.
- `test::FakeHost::level_table` sets the level cap and what each level needs for the fake's level step.
- `FakeHost::without_hello(key)` gives a player whose client has not said hello, or has no Enshwick: the windows a mod shows them wait as the loader keeps them, at most `actions::window::MAX_HELD`, the oldest told closed, and `Installed::say_hello(key)` shows them at the hello (#1154).
- `Installed::drive_until(limit, done)` drives the fake server until `done` holds: it writes the queued transactions, then runs one step of `Ticked::DEFAULT_EVERY`, on the fake's own clock (#1154).
- `FakeHost::vanilla_templates` gives the fake game's template collection
  names, so a test names vanilla templates as a console does (#1134).
- `resources::Output`, the bytes the loader lends a served resource's
  builder, and `Registry::encode_into`, which writes a value into them
  (#1124).
- `WorldError::BadArgs`: a malformed argument or a name the game build
  does not know, such as `Armour_UpperBody` misspelt, no longer reads as
  "refused by the world" (#1306).
- `altars`: `CellBox::grown` widens a zone on every horizontal side,
  `CellBox::footprint_touches` tells whether two footprints meet whatever
  their heights, and `CellBox::union_footprint_area` counts the cells
  that several footprints cover together.
- `content`: `workshops::FLAME_ALTAR` names the Flame Altar's own
  workshop, where the recipes that claim an altar and raise its level are
  made.
- `test`: `Installed::set_saves_refused` refuses the world's saves from
  outside the mod, as another mod's hold or the game's own block does, so a
  test reaches the mod's answer to a refused `World::save`. The shutdown
  lets go of it (#1237).
- `input`: `CommandAction::AnswerDialog` answers the loader's dialog of the number the snapshot gave, a mod's or the loader's own, with a response one of its buttons gives, observed once the dialog closes with it, behind `unstable`.
- `input`: `ClientSnapshot::dialog`, `dialog_buttons` and `dialog_mod` name the dialog that shows by its number, its buttons and its mod, behind `unstable`.
- `ui`: `Response::ALL` and `Response::of_buttons`.
- `abi`: `ClientCommand` gains `answer`, `dialog` and the kind `ANSWER_DIALOG`; `ClientSnapshot` gains `dialog_mod`, `dialog_buttons`, `dialog` and the group `DIALOG`; ABI 12.25.
- `World::change_permissions` takes permission bits from a player in game
  and gives others on top of their user group, so the game's own server
  checks refuse what a taken bit guards: `CanEditWorld` digging, bombs,
  building and breaking, `CanAccessInventories` chests in bases. Each call
  replaces the mod's own change and empty lists end it, also for a player
  no longer in game; a bit any mod takes is gone even when another gives
  it; a change ends when its mod turns off, the player leaves or the world
  ends. `Player::permissions` and the loader's own admin checks read the
  bits in force. Unstable, beside `World::can_build`; Luau
  `enshwick.world.change_permissions()` (#1135).
- ABI 12.5: `HostApi::change_permissions` (#1135).
- Loader: the server rebuilds every player's permission byte from their
  user group each frame (server 26430253), so the loader applies the mods'
  changes in its world step link before every step of the server's world,
  under a fuse of its own, one atomic read while no mod changes any
  (#1135).
- Fake host: `Installed::permission_change` reads what every mod asked for
  an account, and `Installed::respawn` moves a player to a new character
  entity (#1135).
- `abi::in_fixed_range`, the bound the calls that hand the engine a world
  position check: each axis finite and below 2^31 metres either way, the
  range of the engine's 32.32 fixed point.
- `ecs::checked_fixed` converts metres to fixed point, or gives `None`
  past that range; scripts reach it as `ecs.checked_fixed`.
- `abi::Voxel::PER_METRE`, the voxels per metre that `voxels::PER_METRE`
  now names; ABI 12.27.
- `FakeHost::mod_file` puts a file, such as a developer tool's
  `settings.toml`, in the mod's own folder. Each install makes a new folder,
  `mods/<folder>` in the temp folder, so `Load::export_dir` finds it as the
  loader's would; it is removed when the install drops, so tests on threads
  of one process never read each other's files. `Installed::mod_dir` names
  the folder the mod is given.
- Add and document unstable prop placement metadata reads, with copied template and optional local corners.
- Append the headed metadata record and read-only host entry in ABI 12.8, keeping old slots fixed.
- `test`: `FakeHost` answers placement metadata reads from `item_places` and `placement_box`, without edits.
- ABI 12.19: the `rekey_resource` host function serves a key from itself
  as a re-key of another key of its type; inside its patch, a served read
  of that key builds it without its own re-keys. A re-key to itself or to
  another type is a bad argument (#1236).
- Unstable `World::respawn_point` and `World::set_respawn_point` read and move where a player respawns: a spawn point entity with its `PlayerSpawnType` and transform. A move raises the game's own change event, as the game does.
- Unstable typed game event `PlayerSpawnInfoChangeEvent`, with the character, and the base or the save point's scene as a `UniqueSceneId`.
- ABI 12.12: `RespawnPointInfo`, `HostApi::respawn_point` and `HostApi::set_respawn_point`.
- `test`: `FakeHost::spawn_point`, `FakeHost::spawn_point_names` and `FakeHost::respawns_at` place spawn points and respawn points; a set raises the change event as the loader does, and `Installed::respawn_point_moved` raises it as the game does.
- `Window::map(WindowMap)`: a window from the server holds a map. Its
  markers (position, label and the values their run gives) show on the
  player's own Map screen while they hold the window, and the waypoint the
  player sets there runs the map's `on_marker` action with the values of a
  marker within 16 m, else its `on_point` action with the waypoint's x, y
  and z. The server checks each run as any run, and a player gets the window
  only when they may run both actions. Unstable; Luau `{ Map = { markers,
  on_marker, on_point } }` (#1143).
- Loader: the server keeps the map of each window a client holds from the
  text it carried and looks at those players' waypoints every 100 ms; the
  client puts the markers of the newest held window's map on the game's map
  as the loader's own, steps its windows aside while the Map screen is open
  and draws a line saying to open the map. A build that does not reflect the
  waypoint lists "map waypoints" as off with its reason (#1143).
- Fake host: `Installed::set_waypoint` runs what the newest map a player
  holds asks for at a waypoint, as the loader does, and only when the
  waypoint moved (#1143).
- `Frame::back` (Rust) and `frame:back()` (Luau) say when the player pressed
  Back (Escape, or B on a gamepad) over a mod's window. The press no longer
  opens the game's pause menu; the mod decides what Back does. The fake
  loader presses it with `Input::Back`.
- ABI 12.15: `UiExtension` carries `align`, `shift` and `inset`, which place
  a screen panel along its edge and away from it, and
  `UiExtension::placement_holds` checks them. A mod of an older minor keeps
  its panel centered at its edge.
- `Load::extend_screen` and `Load::extend_screen_for` take a
  `ui::PanelPlacement` beside an `ui::Edge`, so a panel can sit clear of the
  screen's own controls; Luau takes a placement table. Unstable.
- `FakeLoader::screen_placements` says where each panel of a screen sits.
- `damage::causes_off` lists the damage causes no filter of `Load::on_damage` gets on the running build, after init; Luau `enshwick.damage.causes_off()`. `DamageCause::to_abi` and `DamageCause::from_abi` convert a cause to and from its ABI number. Unstable (#1181).
- ABI 12.14: `HostApi::damage_causes_off` (#1181).
- Fake host: `FakeHost::without_damage_sites` plays a build without the damage sites of some causes, which `damage::causes_off` then lists (#1181).
- `abi`: `Event::WAYPOINT_CHANGED` with `WaypointData`, and
  `HostApi::waypoint`, which reads a character's waypoint now, ABI 12.16
  (#1187).
- ABI 12.7: `HostApi::transaction_settled` and `abi::TransactionSettledFn`.
  The loader calls a mod back once, after the step that ends a
  transaction's run or once a bound passed.

### Changed

- **Breaking:** the ABI is stable at 1.0: `abi::ABI_MAJOR` is 1 and
  `abi::ABI_MINOR` is 0, so a mod built for ABI 1 loads on every loader of
  ABI 1 at its minor or a newer one. Every headed struct starts at its whole
  size, and the loader reads no struct and fills no list whose entries are
  shorter than that. Rebuild every mod. The ABI 12 minors that other notes
  of this release name never reached a release: ABI 1.0 holds everything
  they added. A behaviour those notes give a mod of an older minor, such as
  a panel kept centered at its edge, is gone with them (#1282).
- **Breaking:** `abi::HostApi` places the entries added since ABI 12.0 with
  the other entries of their domain, so their slots move; the C header
  follows (#1282).
- `interactions::Interaction` is `#[non_exhaustive]`: code outside enshwick builds one with `Interaction::new`, so a field appended later leaves it as it is.
- `effects::Effects` is one pointer to what the mod resolved once, whatever features it resolves, so a copy stays cheap as features are appended. Its methods take `self` instead of `&self`, so code that names one as a function item takes an `Effects` by value.
- `state::ModLocal` methods take `&'static self`, and its value type is `Send + Sync + 'static`.
- The ABI coverage chapter names the probe checks that run on a server copy: a code patch written over padding and read back, a hook at a system's entry, the server world and world transactions. It marks inventory submits and stopping the server as checked in game with a player, and the book check refuses an entry that rests on the game with no such test.
- With the `unstable` feature, `interactions::Interaction` has a new public
  field, `moved`: code built with it that writes an `Interaction` as a struct
  literal names `moved: None`.
- **Breaking:** a `#[script]` method's error type implements
  `script::ErrorKind`, which names the error's kind, or is a `script::Error`
  with a kind of its own; the kind no longer comes from the error's `Debug`
  text (#1300).
- Every public error of the API derives `script::ErrorKind`, so a mod's
  `#[script]` method may return it (#1300).
- **Breaking:** `test::Installed::hover_slot` takes the item's own entity
  as an `Option<Entity>` (#1300).
- Doc examples build entities with `Entity::from_raw`, never the hidden
  `Entity::from_engine` (#1300).
- The content helpers `clone_item`, `list_item`, `clone_station`,
  `list_workshop`, `list_recipes`, `move_recipes`, `add_recipe_to`,
  `derive_recipes_in`, `resize_container` and `clone_image` build into an
  output passed as their last argument and return `Option<()>`, which is
  `#[must_use]`, so a served build copies no vector out (#1130).
- `Stats::watch` is per mod: an entity stays watched while any mod watches
  it, so one mod's stop leaves another's watch, and a mod turned off loses
  its watches (#1130).
- Opening the input starts the client snapshot's reads too, so
  `client_snapshot` answers in a mod's first frame in a game; the fake host
  answers it only after a draw that follows the first ask (#1130).
- Opening the world subscribes the mod's scheduler tick, which waits for
  transactions (#1130).
- **Breaking:** public records, option structs, game events and growing enums
  are `#[non_exhaustive]`; option structs build with `new` or `Default`, and
  optional fields are set by assignment (#1295).
- **Breaking:** the ABI's headed structs and `HostApi` are
  `#[non_exhaustive]`; code outside the ABI builds a headed struct with
  `abi::headed!` or `Headed::blank()`. The ABI version stays 1.0 (#1295).
- **Breaking:** the engine layouts (`BuffLayout`, `ItemLayout`,
  `RecipeLayout`, `LootLayout`, `MenuLayout`, `WorkshopLayout`,
  `ContainerLayout`, `ImageLayout`, `FillTableLayout`) leave the stable
  surface, and `EngineFacts` is sealed (#1295).
- **Breaking:** `World::entities`, `near` and `containers`, every
  `inventory::Reader` read, `Inventories::count` and `slots`, and
  `Buffs::has` and `types` return `Result<_, WorldError>` instead of an empty
  answer off the game thread; `set_label`, `altars::set_base_limit` and
  `Frame::play` return typed errors (#1295).
- **Breaking:** `on_craft`, `on_build`, `on_join`, `on_rename`,
  `container_rule` and `on_skill` take a filter that answers anything
  `Into<Verdict>`, a `bool` and an `Option<bool>` included; `on_chat` takes
  anything `Into<ChatVerdict>`, a `bool` and a `Verdict` included.
  `BuildVerdict` is gone (#1295).
- **Breaking:** in Luau, a filter of `on_craft`, `on_join`, `on_rename`,
  `container_rule` or `on_skill` that answers a string or any value but
  `true`, `false` and nil refuses; before, only `false` refused (#1295).
- **Breaking:** `quests::Holder::Player` holds a `PlayerRef`;
  `Holder::player` builds one (#1295).
- **Breaking:** `Entity`'s field is private and `Entity` has no `Default`
  (#1295).
- **Breaking:** the `ALL` lists of `PlayerPermissions`, `ui::Response`,
  `schema_section::Kind` and `ItemSetCategory` are `&'static [Self]` (#1295).
- **Breaking:** `GameSettings::read` returns a `SettingsRead` (#1295).
- **Breaking:** `World::component` needs the `unstable` feature, and
  `NewBuff::saved` is gone for its `is_saved` field (#1295).
- **Breaking:** error types are named for what failed:
  `console::RunLineError`, `inventory::RunBatchError` and `RunOpError`,
  `item_data::SetItemDataError`, `services::CallServiceError`,
  `state::StoreFileError` and `content::changes::SetFieldError`; `PackError`
  is `#[non_exhaustive]` (#1295).
- **Breaking:** a Luau error the API raises is a table of `kind`, `message`
  and `call`, which prints as `call: message` (#1295).
- **Breaking:** in Luau, `map.uncover` takes a vector, and the fog of war's
  methods stay on its own object (#1295).
- The `Load` methods behind the `typed` feature say that they are unstable
  (#1295).
- A mod's key bindings on the Mods screen say when the game also uses a
  control's key, in place of a note that the game's keys are not checked.
- A served resource's builder that panics turns off only that resource:
  the loader builds the key without it until the game restarts, calling it
  again only in a rebuild of what the game holds, and the log, the status summary, the join line in chat
  and the Mods screen name the resource off. The mod and its other
  resources stay on; a builder's `None` still turns the mod off (#1136).
- A periodic tick handler also runs once at each world's start, before
  the world load handlers, unless it is paused, so a scheduler task queued
  in a world load or join handler of a new hosted game belongs to that
  game (#1136).
- A Luau mod opens `input` only when one of its scripts names it: a pack
  that never names `input` starts no client input reads (#1136).
- The content helpers reserve a build's final length before they copy the
  base: listing an item in a 256 KiB item registry takes one loan instead
  of three (#1136).
- Fake host: a mod whose init or ready fails, or that faults, is off, and
  none of its callbacks runs after that, as in the loader (#1136).
- `content::journal::QuestStep::shown_when` and `done_when` are optional:
  a step left to the loader gets knowledge of its own
  (`QuestStep::owned`).
- `rewards::Action::Quest` takes a quest id and follows that quest; `rewards::Action::AnyQuest` follows every quest, as `Action::Quest` did. In Luau, `"Quest"` becomes `"AnyQuest"`, and `{ Quest = id }` follows one quest.
- `Knowledge::revoke` keeps the seen mark of a flags value, as the game's own grant does, instead of clearing it.
- `Load::add_sound` returns `AddedSound`, the container and its recordings. Breaking.
- `NewSound` takes `takes` instead of `file`, and its scene and other container values in `container`. Breaking.
- `SoundChange` is no longer `Copy`. Breaking.
- Mod sounds are held as `FramelessQOA` instead of uncompressed, and a WAV file no longer has to be 16-bit at 48 kHz.
- `Load::add_buff` hands the type to the loader, which builds the buff
  collection once for every mod instead of once per mod. It refuses an id a
  mod loaded before added, at the init of the mod that added it second.
  Unstable.
- The Mods screen names the game action that shares a mod control's key by the game's own label of it, in the player's language.
- `HostApi::buff_type_add` refuses a GUID whose content id the calling mod
  did not declare with `declare_content`, and warns with both mods' names
  when another mod declared it. `Load::add_buff` declares the id itself.
- `content::changes::Field::MaxStackSize` and `content::changes::Field::Slots`
  compile only with the `unstable` feature, as the stability chapter says. A
  mod without the feature gets a build error where the loader refused the
  change at run time before, and `Pack::parse` in such a mod names a pack's
  `max_stack` and `slots` as unknown fields. Data packs the loader reads keep
  both. Breaking.
- The `item-ui` example also defines Calm in the Fog Survival group.
- The fake host reads the caller of every call first, as the loader does: a handle the loader never gave out answers `Status::BAD_ARGS`, and a mod that is off answers `Status::FAULTED` to most calls; it still logs and reads its fault, settings, folders, language, symbols, constants, resources, the mods, missing mods and what is off. A handle that is neither the mod's, a pack's nor another mod's no longer counts as a data pack of side `server`.
- The fake host checks each argument the way the loader does, before the call does anything, so a null pointer the call needs answers `Status::BAD_ARGS` first.
- The fake host's level step applies the level and experience writes at the next `tick` and raises `ProgressWritten` for the mod that wrote; a write for a character in no level step is heard as `NO_LEVEL_STEP` at the second tick, and the 257th waiting write answers `Status::BUSY`.
- `test::Installed::player_left` also removes the player from the game's players.
- The fake host's scheduler counts its waits on the fake's clock, which only its steps move, so a test that waits sleeps no real time (#1154).
- The fake host has no world while a mod's `init` runs, as the loader has none then: the world's calls answer `Status::UNAVAILABLE` there, as players, entities, events, teleports and spawns do after `stop_world` (#1154).
- In the fake host's build of a served resource, a patch that refuses or hands back bytes it was not lent turns its mod off with the loader's reason; a mod's own served read still skips it (#1154).
- A client that hosts the game gives its own build prediction its player's
  account, so a build filter that judges by account answers the host's own
  cursor as the server's world does. A client that joined a server still gives
  `None`. The fake host gives a hosting client's own prediction its
  `host_key`.
- `on_damage` registers on a build that lacks the hit's layout; then only
  `Impact` is off.
- `HostApi::serve_resource` refuses a new key whose GUID the calling mod did
  not declare with `declare_content`. A key served from its own GUID, a key
  the game's archive holds and an old GUID of the mod's own renames need no
  declaration.
- `HostApi::terrain_material_add`, `HostApi::crafting_prop` and the new side
  of `HostApi::rename_content` refuse a GUID the calling mod did not
  declare, and warn with the name of the mod that declared it. A rename
  onto the game's content or onto the old GUID of a later rename passes.
  The fake host refuses the same calls. Breaking.
- `HostApi::rename_content` refuses a rename from a GUID another mod
  declared, and renames in a cycle. Breaking.
- `Load::rename_content` takes renames only to content ids the mod
  declared first with `Load::declare`, to the game's content, or to the old
  GUID of a later rename. Breaking.
- A console names an action's item or template argument in any case when
  one item or template has that name; an exact name still wins. A name
  several share is refused with their GUIDs, at most eight and then how
  many more (#1134).
- `Load::serve`'s builder takes the base and its `Output`, writes the
  resource there and returns `Option<()>`, so a build allocates once and
  copies nothing out; a builder that built bytes elsewhere ends with
  `out.copy_from(&bytes)`; an `Output` left empty fails the build as
  `None` does (#1124).
- Opening the input with `Load::input`, or a Luau mod's start, starts the
  local player's held reads, so `local_held` answers in the mod's first
  frame in a game (#1124).
- The fake host answers `local_held` only after a draw that follows the
  first ask, as the loader does (#1124).
- The loader reads each archive chunk once when it lists the vanilla items
  that selections pick from: about 50 s per game build in a debug build,
  0.5 s now (#1124).
- Luau runtime: a call into a Luau handler costs about 37% less. A damage
  filter that halves a fall went from about 1.26 µs to about 0.8 µs per hit,
  against about 34 ns in Rust (`cargo bench -p enshwick-luau --bench calls`,
  cases `handler/*`). An object's method is now looked up inside the virtual
  machine, and entering a handler reads the clock once less.
- `Load::rekey_item` and Luau `enshwick.content.rekey_item`: the re-keys of
  every mod apply at once, each from the data its new item has before any
  re-key. In a chain of A to B and B to C, A now takes B's data, where it
  took C's (#1236).
- Needs Rust 1.100 (#1122).
- Terrain materials: a client that serves no terrain material builds the
  palette worlds, effects and looks as copies of the game's, without
  decoding them; on client 26430625 a build of the 145 palette worlds took
  40.7 ms.
- Luau's `extend_screen` and `extend_screen_for` take a placement table,
  `{ edge = "Right" }`, where they took an edge name. Unstable.
- `Load::add_terrain_material` and `terrain::NewTerrainMaterial` need the `unstable` feature, until the game shows a mod's material; Luau `enshwick.terrain.add_terrain_material()` is marked unstable (#1181).
- Item selections need the `unstable` feature, as the two fields they change do: `Load::change_items`, `content::changes::Items`, `ItemTraits`, `ItemsChange`, `Target::Items`, `Field::selectable`, `ValueError::NotSelectable`, `Installed::item_changes` and `Pack::selections`. A data pack's item selection read without the feature is refused as one that changes nothing (#1181).
- Loader: one watcher reads the waypoints every 100 ms after the step,
  while a mod hears `Event::WAYPOINT_CHANGED` or a client holds a map. It
  raises the event and runs the maps of carried windows on each change.
  A build that does not reflect the waypoint lists "waypoints" as off with
  its reason, in place of "map waypoints" (#1187).
- Fake host: raises `Event::WAYPOINT_CHANGED` after a step and answers
  `HostApi::waypoint` from its components, as the loader does (#1187).
- Fake host: `set_waypoint` runs a map only for a waypoint inside the
  map's frame that moved, remembered while no map is held, as the loader
  does (#1187).
- Loader: the watcher stops once every mod that hears the event is off,
  and a panic in a map's run turns off only the maps, listed as "map
  runs" (#1187).
- `World::when_settled` waits through the loader. Its handler runs after
  the step that writes the transaction whole, a scheduler pass sooner
  than before. Opening the world no longer subscribes a tick for the mod.
  When a hosted game ends, the handler runs at once with the transaction
  failed or expired, never in the next game.
- A transaction whose undo data expired still lists the props it placed,
  which stand in the world, until the world ends.
- Fake host: `end_game` fails or expires the game's transactions as the
  loader does and runs every `World::when_settled` handler still waiting;
  waits run only after a step, never at a world's load.

### Fixed

- Two data packs no longer share one `ModLocal` value, so each pack's `World`, `Effects`, map, input, interaction targets and buff types act under its own handle.
- A reply to a command typed in chat goes to that player's chat whole, a
  one-line reply of a done action included. Before, that reply went as a
  notice: beside an interaction prompt it drew in a warning colour on the
  prompt's line and ran off the screen, and the game's own notice for the
  same change could hide it (#1172).
- A script error from an `io::Error` has its `io::ErrorKind`'s name as its
  kind, such as `NotFound`, not `Os` or `Custom` (#1300).
- The Luau definitions no longer promise a `Ticket` from `inventory.submit`,
  leak a link from `change_quest`, or call `can_build` a yes-or-no answer
  (#1295).
- Fake host: a prop a transaction places has its position, and loses it
  when the transaction is undone (#1136).
- A joined client reads a server mod's settings again: the stat values of
  the Character screen and the settings snapshot shared one control
  number, so the client read every snapshot as stat values and its Mods
  screen showed no server settings. The control messages move to version
  4, so a loader of an earlier release reads none of them and a join with
  mods of side both gets the line naming what the player needs.
- `effects::Effects::teleport_player_to` answers `WorldError::Unavailable`
  instead of `WorldError::Gone` on a game build that does not reflect
  `CurrentTransform`, when both players are connected.
- A mod buff type shows its own icon on a client that read the buff
  collection before it showed mods' icons. The loader writes the icon into
  the collection the game holds once the client shows them. Unstable.
- A fall that a damage filter makes lethal kills the player: the game
  records the death and `PlayerDied` comes with the cause `FallDamage`. A
  lethal fall that a filter spares records no death. The fall's own death
  decision now follows the health the filters left.
- The fake host runs build filters as on the game's worker threads, where
  world reads answer `WRONG_THREAD`, and its player reads refuse off the
  game thread, as the loader's do.
- `FakeHost` refuses a client command while one of its kind waits only for
  the same mod, as the loader does, so another mod's waypoint, crafting or
  item request, or command of the same kind no longer refuses a mod's own;
  a mod reads and cancels only its own commands (#1287).
- `input`: a press whose own held action opens a screen, as an interaction opens a chest, ends observed, not cancelled as another screen.
- `input`: `CommandAction::Host` plays a world and character whose saves sit in Steam's cloud storage, not only in the local one, where the game refused to create the game.
- `input`: `CommandAction::SetWindowText` keeps its text in a carried window's field, which the game's own text field had written back over at its next draw, and ends observed only once the drawn field holds it.
- A carried window's text field drawn again after its Run starts empty, instead of showing the last text and sending it again with the next Run.
- A server's carried windows close when the client leaves the world for the main menu, so none stays over the menu or keeps the Mods screen from opening.
- `input`: `CommandAction::Host` and `CommandAction::Join` fail at the main menu within a frame or two when the game shows its own error that it could not create the game, instead of `Failed(TimedOut)` after 20 seconds; a host is `Failed(Unknown)`, a join names what the client can tell.
- A client look or move that waits for another mod's to end is cancelled with `TimedOut` after two seconds, as a command that waits for its effect is; one the builder takes late holds its whole hold, timed from when it was taken.
- When a mod's rules for who may run its actions change, the server sends
  each client that mod's carried controls again, not those of every mod
  with actions, and asks no other mod which actions a player may run. A
  rules change that comes while a send is on its way goes at the next look
  (#1235).
- A mod whose commands turned off after a handler panicked in a typed line
  shows the feature `commands` off on the Mods screen and in the status
  summary, and `commands::list`, the console's `enshwick help` and the
  remote list leave its commands out (#1235).
- While the chat commands are off after a fault, a chat line that starts
  with `/` and a mod's command name or alias still leaves the chat, unrun,
  so the words typed for the mod reach no other player (#1235).
- Loader: a game a client hosts applies its world's disabled recipes at every
  world load and applies an edit of the file within a second. The client
  took its own list, sent back to it through its own connection, as a joined
  server's list. It then kept the rules of that moment: none at the first
  world load of a game process, and never an edit while the world ran.
- Loader: players who join a game a client hosts get its disabled recipes.
- A mod that declares a content id keeps it when a mod loaded earlier renamed
  from its GUID: the loader drops that rename and the resources that mod
  serves under the GUID from another base, a chain of that mod's renames
  through the GUID skips it, and a warning names both mods (#1190).
- Fake host: a content id declared after another mod's rename drops that
  rename and its serves, as in the loader (#1190).
- A mod item shows its own icon on a client that read the item before it
  showed mods' icons. Once the client shows them, the loader builds every
  served resource again that asked for them before, buff types included,
  and writes the icon into the copy the game holds.
- Escape, or B on a gamepad, closes a loader dialog again without an
  answer, and the pause menu does not open. The press binds to the game's
  own popup window, so it no longer crashes the client. While a dialog
  shows over a loader or mod window, or the Mods screen, the dialog takes
  the press, and the window under it stays open.
- Back (Escape, B) reaches a loader or mod window, and the Mods screen,
  only while it was drawn in this or the last frame, so a press after the
  game's own popup closes, or under a Mods screen that turned off, no longer
  goes to a panel the game no longer draws.
- A mod window whose mod id and window id together run long no longer
  stops the client: the game takes window names of at most 64 bytes, so a
  longer name goes to the game as a short one made from its hash.
- `FakeHost`: a mod that calls `fault` gets the line the loader writes,
  `off: <reason> (E2003)`, with its error code.
- A stat kind with a group shows its Character screen row even while the
  game's own list of that group is empty, such as Fog Survival outside the
  Shroud.
- Mods' item slots, the hovered inventory slot, the Character screen's stat
  rows and the container rules turn off, with the entry in the log, on a
  game build that moves a field they share with the game, instead of
  writing to the old place. A Character screen group whose builder the
  build swaps with another group's shows no rows. The hovered inventory
  slot needs only the fields it reads, and a build without the Fog Survival
  builder's breakdown routes keeps every group's rows but those of an empty
  group.
- The fake host answers `send_event`, `net_send`, `stat_watch`, `set_config`, `recipe_rule` and `item_data_get` as the loader does: a send before the events are sealed reaches no one, a message only goes on a channel the mod opened, and a watch, settings write, recipe rule or item data read checks what the loader checks, in its order.
- A second mod named with `other_mod` has only what it asked for itself: sending the mod's events, writing levels without asking, reading altars it did not open and writing the mod's settings answer as the loader answers.
- The fake host's level step lets each gain go once the step ends, answers a level or experience write with no world served `Status::UNAVAILABLE`, and as a hosted game ends drops the writes handlers ask for and starts the next game's characters afresh.
- `FakeHost`'s rebuild of a served resource now runs as the loader's: the
  patches of every mod that built the bytes of the game's first build run
  again, a mod turned off since included, over the base kept for it, then
  the keys whose builds read it; a rebuild of a key the game never built
  runs no patch.
- `FakeHost` refuses a rebuild as the loader does: from a mod that is off,
  of a key the mod does not serve, of a key whose base was not kept, and of
  a build of another length.
- The docs of `content::rebuild` and the host's `rebuild_resource` say a
  rebuild runs the patches of a mod turned off since the first build.
- `FakeHost::templates()` lists its templates in the game's template collection and serves `template.name`, so `vanilla::template("Enemy_Wolf")` finds the fake's creature and a typo names the near ones (#1154).
- The fake host names a served resource whose builder panicked as the loader does, such as `served item <guid>` (#1154).
- A damage filter site that a game build lacks turns off only the causes it
  serves: hits, falls, the shroud, drowning, freezing and admin kills each
  arm on their own. The off line in the log, the status summary and the Mods
  screen names the causes the filters no longer get. Before, one missing site
  turned off every cause.
- Support the current dedicated server (game build 1326332): game settings remain available without a world fishing difficulty, native pickup stacks follow the running build's layout, and terrain operations use the reflected world height.
- Mods screen: a mod without a settings button keeps a place as tall as
  the Details button the game draws, rather than a height measured at
  1280x720, so the Details button stays in the same place in every row at
  any resolution and interface scale, beside icons or text buttons (#1192).
- The loader's slot widget benchmark helper is built only for tests and
  the `test` feature, so the shipped loader no longer carries it (#1192).
- `HostApi::terrain_material_add` and `HostApi::serve_resource` answer a
  late call as too late before they look at the GUID.
- The fake host answers a rename after init as too late, as the loader does,
  and keeps each mod's renames apart.
- `Load::rename_content` keeps no rename the loader refused, so an item
  added after a refused rename is served under its own GUID alone.
- A panel added with `Load::extend_screen` shows beside the Backpack,
  Character, Map, Journal, crafting and Skill Tree screens: its window now
  draws just above the in-game menu that draws those screens. Beside every
  screen it stays below that screen's popups, such as the split stack menu,
  and below the tooltips and the item being dragged.
- The `item-ui` example registers its server half (the Luck and Calm each
  joining player gets, and the Lucky affix on crafted weapons) on every
  side, so it works in single player and in a game a client hosts.
- Terrain materials: the end of a joined session takes both the provider's
  state with a session and the one with none from the game build, so a build
  that renumbers the provider's states keeps the switch back to the client's
  own terrain ids, or turns off only that switch with a message naming the
  state the build lacks.
- Terrain materials: the end of a joined session takes the provider's state
  with no session from the game build, so a build that numbers the
  provider's states differently turns off only the switch back to the
  client's own terrain ids, with a message naming the build, instead of
  switching at the wrong moment.
- A client that hosts a game tells the hosted server's world from its own
  by the server's thread from its start. Before, a build without the
  post-step link, or a panic in the step's work, left client game events,
  notices and the freeing of handed lists stopped for the whole hosted game,
  with no reason shown (#1134).
- A client without the server's state link lists its notices off with the
  reason, and its own game events too when a mod subscribed to them, since
  it cannot tell a hosted world from its own (#1134).
- A second Enter after a text field in the Mods screen or a mod's window
  saved its text no longer presses the window's Back button. The arrows
  still move the selection, and Back takes Enter once reached (#1134).
- `Map::uncover` and `Map::uncover_all` uncover the fog of the player who
  hosts a game on their client; they failed with `Unavailable` (#1124).
- On a game build without the event streams, the craft filters and the
  item event filters are listed off with the entry the build lacks, beside
  the game event delivery, and by the event move when it does not link
  (#1124).
- The fake host reports the local input as requested once opening the
  input or a `local_held` ask started the reads, as the loader does
  (#1124).
- A message a server mod sends a client after its hello and before the
  client took the server's welcome, or while its link starts over, now
  arrives once the client takes messages, instead of being lost.
- A player whose slot clears or is taken by another player before the game
  removes them now raises `PlayerLeft` once, as who joined there.
- A game build without one building constant keeps the world loaded,
  shutdown, step and player left events; only the building events go off.
- `actions`: one run of an action asks its `at` once. Before, a
  per-player action that named a player asked it twice per run, so a mod
  that acts in `at` acted twice.
- `altars`: `Load::limit_altar_level` finds the altar's upgrade recipes by
  the altar's workshop, never by guessing that the workshop of the first
  upgrade from level 0 is the altar's. A fake host's
  `upgrade_recipes` for the altar now name the workshop
  `workshops::FLAME_ALTAR`.
- A screen keeps its keys, tab clicks and hover while a mod's panel shows beside it: the Backpack closes on Escape and switches tabs again, and so do the chest screens. Only a click on the panel's own widgets goes to the panel.
- A panel beside a screen of the in-game menu shows only on its own tab: switching from the Backpack to the Character tab no longer leaves the Backpack's panel over the Character screen. A panel on the in-game menu itself still shows on every tab of a menu opened as a whole, and a panel beside the Social tab draws above the menu.
- With the `unstable` feature, `Frame::open_screen` names the in-game menu's tab the player sees, not the tab the menu opened on, and `Load::on_screen_changed` fires on a tab change. A server mod's window steps aside for the Map tab as it does for the Map screen.
- The item-ui example draws its panel at the Backpack's left edge, under the backpack's slots, instead of over the game's item details.
- In a game hosted from a client, the host's own player reads the game's
  language in `World::language_of` and in a `BuildingPlaced` or
  `BuildingRemoved` handler, where it read the fallback before its hello
  arrived. The fake host answers the same (#1237).
- `input`: a waypoint or ping whose metres reach 2^31 on an axis, past the game's fixed-point range, is refused on a joined client too.
- `Load::remove_quest` keeps a quest that another mod's step in a vanilla quest, lore page entry or item set asks for, not only another mod's own quest.
- A lethal fall that a damage filter spared no longer counts as a death:
  the game decided on the death from the damage before the filter, so it
  recorded a player death and the loader raised `events::PlayerDied` for
  a player who kept their health (#1146).
- Loader: `HostApi::spawn`, `drop_items`, `teleport`, `weather_at` and
  `ui_markers` refuse a position past the fixed point's range with
  `Status::BAD_ARGS`, where a NaN had landed at 0 and a huge value at the
  range's edge; `build_rights` and `world_persists` refuse a corner past
  it, not only one that is not finite.
- Loader: a placed prop or block is refused at 2^29 metres
  (`Voxel::END` voxels) or more on an axis, the world's voxel range,
  where it had been let through up to 2^30 metres.
- Loader: a server window's map shows its markers in range and leaves off
  one past the fixed point, where one such marker had cleared them all.
- Loader: a server sound placed within 64 metres below 2^31 reaches remote
  clients, which had refused the position as it rounded to `f32`.
- `abi`: `SoundPlay`, `SoundSteer` and `SoundAudience` are in bounds only
  with a position in that range, not every finite one.
- Fake host: refuses each of these positions as the loader does, after
  the same checks the loader runs first, and a placed prop or block
  outside the voxel range.
- `Load::remove_quest` logs and leaves out a removal while a step of another mod's quest asks for the quest or one of its steps, by its id or through a game query such as one of `Load::add_query`, following the queries it names in turn; before, only a step that named the quest's id itself held it (#1262).
- Quest events follow the knowledge both the world and the player twin of a game query read, not only one twin's (#1262).
- `Load::rekey_item` and Luau `enshwick.content.rekey_item`: re-keys that
  form a ring of three or more items rotate, where each item took the data
  of the item two steps on. A re-key joins the ring once its mod is built
  against ABI 12.19 (#1236).
- Every published crate carries the license text in its package (#1293).
- A stat kind's Character screen row shows from the first frame the screen
  is open in every group, also in an empty group whose builder runs before
  the Main group's: the loader builds the row itself instead of copying a
  game row, and links a group's builder only when a kind shows in it.
- A build that reorders the Character screen's groups still gives each
  group's rows to its own builder, found by the text the builder reads.
- Two groups whose builders a build finds at one function show no rows,
  with the reason, instead of rows under the wrong header.
- The Character screen's rows no longer turn off when a build moves the row
  list's count, which the loader does not read.
- Loader: a served resource whose length the game's archive map stores cut
  to 24 bits is built from all of its bytes. The client's 44.66 MB
  `VoxelTemperatureResource` part was served as its first 11.1 MB, and the
  game, which reads it by its own header, crashed as a world loaded.
- A mod's read of such a resource from the game's archive returns all of
  its bytes, not the first 11.1 MB.
- Loader: every served resource the game holds is followed by zeroed bytes,
  a page or a sixteenth of its size where that is more. The game reads some
  resources past their end, such as `VoxelTemperatureResource`, which it
  reads in whole layers, so a world whose mods served one, even unchanged,
  crashed the client as it loaded.
- Loader: the game's map key opens the map under a window from the server
  that holds a map, with whatever key, mouse button or gamepad button the
  player bound to it. The loader adds the map's keys to the keys the game
  lets through its windows while such a window shows, and gives the game
  its own keys back once the window closes, steps aside for the map, the
  game opens its own popup or a text field of any window has the caret.
  Other game keys stay held under the window.
- Loader: a window from the server that holds a map draws an Open the map
  button under its map line, which now only says what the window marks
  there. The window takes the game's own keys while it
  shows, so the map key did not open the map and its markers could not be
  used. The button stays off on a build that cannot open the Map screen,
  and a press the game's queue refuses is tried again for about a second.
- Terrain materials: once a game a client joined ends, the client serves
  its own terrain ids again, with the mods that game turned off back on, so
  a world it hosts next names its mods' materials even when the loader does
  not see the hosted game start.
- Terrain materials: a panic while taking a host's terrain ids no longer
  keeps a client from serving its own again; while serving its own is off,
  a client takes no host's ids.
- Terrain materials: a client whose join ends before play starts, because
  the connection fails, the server is full, the password is wrong, the host
  kicks it or the player backs out, serves its own terrain ids again, with
  the mods that join turned off back on. The client no longer waits for a
  hosted start to do so, and the switch also works while the interface is
  off.
- Terrain materials: a client that joins a game takes the terrain ids its
  host serves before it connects: a dedicated server lists them in the Steam
  rules `enshwick.terrain`, a hosting client in its lobby. A client whose
  clone record differs from the host's, or that never had a removed mod,
  now draws that mod's ground as the host's fallback instead of drawing
  nothing or another material.
- Terrain materials: a client running a mod that adds terrain and that the
  server lacks, loaded before a terrain mod the server runs, is refused a
  dedicated server's join with a dialog that names the extra mods (error
  E3002), since the later mod's material would have another id there; so
  is a client that cannot take the server's terrain ids. In a hosted game
  the client joins and reads a note.
- Terrain materials: each world records the materials it was served in
  `<stem>-mod-data/enshwick/terrain.toml`, and a dedicated server places the
  removed mods' materials the worlds of its save folder held first, so a
  world's own ground keeps a free id when more materials are recorded than
  ids are free.
- The fake host refuses a data pack or another mod an event, point, content
  id, stat or affix named in the mod's namespace, as the loader does (#1296).
- The fake host writes one element of a list setting by its key, such as
  `per_level[2]`, as the loader does (#1296).
- A dialog of a data pack or another mod names its owner in the fake host's
  client snapshot (#1296).
- Loader: a mod's panel beside a game screen no longer shows its first item
  slot as selected when the screen opens or the player switches to another
  screen. A panel slot takes the selected look only under the cursor, from a
  gamepad move or from a click, and the screen's own selected slot stays the
  only one.
- Loader: a loader or mod dialog over a loader or mod window takes the
  mouse and the keys alone. A click on its buttons answers it, and nothing
  in the window under it reacts: no second dialog from a button behind it,
  no page change from the arrow keys or Enter.
- Loader: a mod's item slot shows the game's hover look under the cursor,
  as the inventory's own slots do, and joins its window's gamepad
  navigation.
- Loader: the interface demo's HUD samples stay on the HUD after its window
  closes, until they are turned off again or the world ends; a reopened
  demo shows the samples' toggle and bar as they were.
- A mod settings slider shows the number it is dragged to while the drag
  lasts, as the game's own sliders do, instead of the stored value.
- Under a loader or mod window in a world, the character takes no input:
  besides the camera and movement, interacting, attacking, jumping, dodging
  and the hotbar keys wait until the window closes, as under the game's own
  screens. The cursor and this hold turn on and off together.
- Escape closes the loader's interface demo window without opening the
  pause menu.
- Enter in a text field of the Mods screen or a mod's window saves what
  the player typed. Before, it pressed the window's Back button and the
  typing was lost. While a field types, the arrow keys and the stick no
  longer move the selection.
- In a world, a loader or mod window or dialog shows the mouse cursor and
  takes clicks, and the camera and the character no longer move under it.
  Escape closes a loader dialog, and steps back in a carried window: it ends
  the typing, then leaves an open form, then closes the window, without
  opening the pause menu.
- A page of the Mods screen, and the list after it, opens at its top
  instead of where the page before it was scrolled.
- Mod settings sliders show their value: a whole number for whole settings,
  else two decimals.
- A click on a text setting of the Mods screen starts the typing.
- A disabled recipe leaves the crafting menus (by hand, at stations and at
  survivors); before, only the server refused it.
- `Frame::hovered_slot` and a mod's slot's `hovered` follow the mouse cursor
  instead of the slot the player selected; with a gamepad they name the
  focused slot. Unstable.
- Back on a loader dialog binds only to a popup node the game holds, so the
  client no longer faults when the game names the popup's window another
  way.
- Fake host: a raw change of a stack size or container slots, which a mod built without `unstable` cannot name, is taken or refused as the loader does, fixed and live, instead of always refused (#1181).
- Fake host: a live change starts as "times 1" whatever its record says, as the loader starts it (#1181).

## [1.0.0-alpha.17] - 2026-11-15

### Added

- A development build of the loader states a version no release takes,
  `<release>+dev.<commit>`, such as `1.0.0-alpha.16+dev.5f647f46`, on the
  main menu line, in the start log, the console's `enshwick` line and the
  status summary; the log, the console line and the status name the ABI
  version beside it (#1114).
- The loader finds the client's input builder, the HUD's own screen toggle,
  the in-game menu's tab and the crafting menu's recipe browser on every
  kept client build (#1114).
- `Input::local_status()` reports the local input sampler's cached flags
  and sample age without starting reads; Luau
  `enshwick.input.local_status()` (#1118).
- `Input::client_snapshot()` copies the client's state for any thread: the
  session, the world, the open screen and the one it returns to, the
  screen's host, the in-game menu's tab, the crafting menu's highlighted
  recipe, the local player and its held controls; Luau
  `enshwick.input.client_snapshot()` (#1118).
- `Input::client_command()`, `cancel_command()` and `command_status()` open
  or close the game's screens, choose the menu's tab, turn the camera once,
  hold a direction for at most 250 ms and highlight a recipe in the open
  crafting menu, each with an id and an outcome the client's own state
  confirms; the player's own input cancels a look or move; Luau
  `enshwick.input.client_command()` (#1118).
- `mods::loader_off()` lists each loader part and feature that is off, with
  its reason and time; Luau `enshwick.mods.loader_off()` (#1118).
- `ItemInfo::placed_entity_template` names the template a player places
  from an item (#1118).
- ABI 12.1: `HostApi::local_input_status`, `client_snapshot`, `loader_off`,
  `client_command` and `client_command_status`, with `LocalInputInfo`,
  `ClientSnapshot`, `ClientCommand`, `ClientCommandStatus` and `LoaderOff`;
  `ClientCommand::in_bounds` checks a command's own bounds (#1118).
- Fake host: the client snapshot, the sampler status and client commands
  answer as the loader does, with bounds refused and statuses the test sets
  (#1118).
- Loader: one detour on the client's input builder writes a look or a move
  after the game's own pass, and one on the recipe directory column reads
  and highlights the crafting menu's recipe; each costs one atomic load
  until a mod hands it a command (#1118).

### Changed

- ABI 12.0, the shape the ABI freezes in; every mod rebuilds for it (#1106):
  - A mod id is only `<author>.<name>` everywhere: manifests, points, packs,
    the join check and item data kinds.
  - `HostApi` is grouped by domain and renamed by one pattern
    (`request_*`, `define_*`, `subscribe_*`, `set_*`); every entry takes the
    mod handle and answers a `Status`, and the C header asserts each offset.
  - New statuses: `Status::LOADER_FAULT` for a fault inside the loader,
    `Status::BUSY` for a full queue or a spent rate and
    `Status::TOO_SMALL` for a short buffer; `MISSING`, `REFUSED` and
    `BAD_ARGS` keep only their own meaning. An unknown enum value or flag
    has one rule, stated in the ABI module.
  - One form each: `Guid` for every GUID, metres as `[f64; 3]` for every
    position and extent (building zone checks included), `u8` 1 or 0 for
    yes and no, `u32` for lengths and counts, and time fields named for
    their unit (`_ns`).
  - A field holding a player's character entity is `character`, a
    `PlayerKey` of an account `account`; struct suffixes name their role
    (`*Data`, `*Info`, `*Spec`, `*Request`).
  - `PlayerInfo` is headed and can grow, keeps a whole name of up to 128
    bytes and has room for further permission bits; `ActionCall` points to
    its `PlayerInfo` and `ActionTarget`, so both can grow.
  - Damage amounts are a pointer and a count sized to the running game's
    damage types (13 on the current build) instead of a fixed array.
  - Lists cross the ABI as a pointer and a `u32` count under one rule, and
    the structs that must grow carry a header.
  - A null callback from a C mod is refused with `Status::BAD_ARGS` instead
    of being called.
  - Every callback and `HostApi` entry states its calling thread, lifetime,
    re-entrancy and panic rules.
  - `ActionCall::SHEET` is gone: `ActionCall::ALLOWED` asks a mod only for
    the ids of the actions a player may run, one per line, and the loader
    chooses carried controls from it.
  - `HostApi::chat` refuses key 0 with `Status::BAD_ARGS`; the new
    `HostApi::chat_all` sends to everyone and `World::broadcast` uses it.
  - Knowledge changes go through one `change_knowledge` with a headed
    `KnowledgeChange`; `run_action` takes its target, `transaction_commit`
    its actor, `set_game_settings` a mask and `change_data` an optional
    change id.
  - `crafting_prop` takes no engine facts from the mod.
  - A resource patch's output lies in a buffer from `resource_buffer`, its
    only form; the doc states which threads run a patch and how long its
    output lives.
  - Survivor lookups and survivor status menus chain across mods in load
    order instead of belonging to the first mod; time speed shows as
    chained.
  - Dropped: `raise_base_limit` as an entry, `BuildTable`, definition texts,
    `ChunkData.index`, the 11.x fallbacks and the commands' name field.
- The world module leaves `unstable`: `World` with its entity and component
  queries, component writes, players, accounts, chat, notices, saves,
  vitals, kicks, bans, chat mutes and join rules, and `Load::world`,
  `Load::on_rename` and `Load::on_join`, in Rust and Luau; props, build
  rights, captures and transactions stay `unstable` (#1106).
- `Arg::template` takes a template from a list the client's window builds
  from its own game and searches as items are; `Value::Template` carries
  it, and the server refuses a template its game does not know before the
  handler runs. Luau `enshwick.actions.template` and
  `enshwick.content.templates` (#1106).
- Loader: an entity call on a build without the world layout fails with its
  own error instead of naming no server (#1106).
- Loader: release builds carry the release signature of the stub and the
  loader; at start the loader checks both off the game thread, and a build
  without a valid signature runs as before while the log (code E1011) and
  the Mods screen name it an unofficial build (#1106).
- `enshwick.h` ships with each release, its comments name C types, and it
  asserts sizes and offsets, the packing and an x64 target; the C++
  manifest has a constant initializer (#1106).

### Fixed

- A held-controls read that went stale stays apart from one never made,
  and the loader logs once why a step found no mask: no row passed the
  interface's local player check, or the row had no player input (#1114).
- `host_version` and the Mods screen's own row state a development build's
  version, as the log already did (#1118).

## [1.0.0-alpha.16] - 2026-11-15

### Added

- `Load::on_join` asks a mod's rule for each account that joins the server,
  before its player enters the world; a refused account gets the game's own
  reply for an account on the ban list, so its player reads that the host
  denies access and loads no world, and the ban list stays as it was. A
  machine that already joined is never refused. On a build without the join
  path `on_join` fails at init, so the mod can choose another way. Luau
  `enshwick.world.on_join` (#1100).
- ABI 11.30: `HostApi::join_rule`, `JoinCall` and `JoinRuleFn` (#1100).
- Fake host: `Installed::join` asks the mod's join rules as the server does
  (#1100).
- Loader: the join check links the game's join message handler only when a
  mod has a join rule, keys accounts as the game does, reads a join without
  allocating and logs refusals at most every 10 seconds; the per-mod profile
  times join rules (#1100).
- `Actions::on_refused` hears each run of the mod's actions that the platform
  refused before the handler: who ran it, from where, the action, the text or
  values given and a typed `RefusedReason`, after the caller got the answer;
  Luau `actions:on_refused` (#1094).
- ABI 11.29: `ActionCall::REFUSED` tells a mod of a run the loader refused
  before asking it, with the appended `ActionCall::via` and
  `ActionCall::reason` and the `ActionCall::REFUSED_` reasons (#1094).
- `PlayerInfo::is_admin`, `PlayerInfo::admin`, `PlayerInfo::without_character`,
  `PlayerInfo::name_text` and `PlayerKey::from_hex` (#1094).
- Fake host: `Installed::refuse_run` tells the mod of a run the loader
  refused, as the loader does (#1094).

### Changed

- Draw a carried window's fields without building their values or option lists each frame (#1085).
- The book's stability chapter names every call and type behind the `unstable` or `typed` feature, such as `Load::add_sound`, `Load::limit_altar_level` and the content calls that take typed items; `cargo xtask check` fails when a gated public item is missing from it.
- The book explains why a game update needs no Enshwick update (`concepts/game-updates.md`), lists what a mod gets from Enshwick in its introduction, and says what a Luau call costs.
- The page on how ids are namespaced covers mod commands: the name from the mod's id, the alias rules and what the loader refuses.
- Loader: every feature asks the mods' callbacks through one helper, which
  skips mods that are off and times each call; a refused registration, a
  setting write and the other converted calls answer the same statuses as
  before (#1104).
- Loader: every domain returns errors of its own, and only the layer that
  answers mods turns them into statuses; every call answers the same status
  as before (#1108).
- Loader: the survivor, altar, interface, stats and actions callbacks are
  asked through the one helper that skips mods that are off and times each
  call (#1108).
- Server console: a line that was not run, or that read no world, names its
  reason, such as `WrongThread` or `InStep`, instead of a status
  number (#1108).
- Loader: every entry of the host table checks its arguments before it acts,
  so a call with a null out pointer is refused with `BAD_ARGS` before
  anything happens, where some entries spawned, dropped or ran an extension
  point first (#1083).
- Loader: a mod that is off gets `FAULTED` from every entry it calls, also
  when it passes a malformed argument (#1083).
- Loader: a refusal the loader logs, such as a service published twice, is
  logged as the calling mod's warning with the reason, the same way for
  every entry (#1083).
- Loader: a lookup of one player reads that player alone instead of
  building the list of every player (#1083).
- `Effects::drop_items` answers `WorldError::Missing` when the build lacks
  the item lookup or no item registry or world is there yet, and
  `WorldError::Refused` only for an item the game does not have (#1112).
- A mod's texts need English and Ukrainian only; a language without a key
  shows the English text. The loader's own texts follow the same rule
  (#1103).
- Loader: a client's hosted game's end forgets the players seen joining and
  the queued building events with the other parts' state (#1103).
- Loader: every way an action runs (a control, a panel, a window, chat, the
  console, a remote caller) passes one admission and one reply path. A
  player's runs from the interface and chat share one rate, 5 a second after
  a burst of 10; administrators, the console and remote callers are not
  rated; every refusal answers the caller with its reason, the first of a
  flood alone (#1094).
- Loader: a reply of several lines from a control or panel shows as one
  notice with its lines joined by ` / `, as a command's reply outside chat
  does (#1094).
- Loader: a settings change and a query over the rate of an administrator's
  client are refused by the same token bucket as every other rate (#1094).
- Fake host: an interface run with arguments out of the loader's bounds is
  refused before the mod and tells the mod's `on_refused` without the
  arguments, as the loader does, from `ask_action_at` too (#1094).

### Fixed

- Keep a carried window a mod shows a player whose client has not said hello yet, and show it when the hello arrives, so a window shown at join is no longer lost; a client without Enshwick holds at most eight until its player leaves (#1085).
- Show again the carried windows a client held when its link to the server starts over (#1085).
- Answer an interface run whose text is longer than its argument takes with the argument's bound, as a typed line is answered (#1085).
- Loader: a control is declared in one step, so two threads declaring the
  same control can no longer both be granted it (#1104).
- Loader: a panic in the loader's code of an entry turns that one entry off,
  lists it for the status summary and the Mods screen, and later calls to it
  answer what the panic answered (`REFUSED`) once the caller is checked;
  before, the panic was only logged (#1083).
- Loader: a panic inside a mod's callback that an entry ran turns that mod
  off and blames it, instead of leaving the crash blame on the mod's marker
  (#1083).
- Fake host: an inventory request is refused as the loader refuses it, for
  more operations than a request holds, an invalid operation, or a client
  that hosts no game, so a mod's test fails where the game would (#1083).
- `Input::local_held` returns the local player's held controls in a world
  again: the loader read them before the game's interface system took its
  player, so every read answered `None` (#1109).
- A game build whose interface system lays out its player query
  differently turns the held controls off with a log line instead of
  reading the wrong memory (#1109).
- The fake host's `local_held` answers `None` at a mod's first ask, as the
  loader does, which starts its reads there (#1109).
- Every loader feature that turns off is listed in the status summary and
  on the Mods screen: the server's game events on a build without their
  layout or step, and a loader code patch skipped or given up, which now
  turns off its own feature and ends in a fault code when the game's
  threads kept it out (#1112).
- A panic in one part's start or end of a hosted game turns off that part
  alone, not the world loads and session ends of every part (#1112).
- The status summary and the console's `enshwick mods` answer name a mod
  file refused before its manifest read without a version (#1112).
- Loader: a data pack that turned off keeps its file hash in the join
  refusal, so the player sees whether their files differ from the server's
  (#1103).
- Loader: a mod dialog that belongs to a world closes with it when a hosted
  game ends or the client changes servers, and its mod hears the closed
  answer; a server mod's dialog and one a client mod queued in a world belong
  to it (#1103).
- Loader: whether the host of the client's lobby runs Enshwick, and the
  lobby entry's check, end at the client's next join, so a vanilla server
  joined after a modded friend's game gets no hello, and entering the same
  lobby again checks the host's mods again (#1103).
- Loader: one move of a world's event streams reads at most 64 streams, the
  engine's ceiling, on the server's world too (#1103).
- Mods screen: the Details and settings buttons show the game's icons again;
  the small button's look is found among the button's looks, not across its
  other fields, and when the icons do not read the log names the check that
  failed.
- Mods screen: without icons, a gear that opens only key bindings, such as in
  the main menu, reads "Key bindings" instead of "Settings".
- Mods screen: a mod file refused at start (Windows does not load it, it was
  made for another Enshwick, its manifest does not read, or its folder holds a
  second mod) shows as off with its reason, and the main menu line, the chat
  line at world load and the status count it. The reason says whether to
  update the mod or Enshwick, and a manifest mistake asks for a fixed version
  instead of a new download; a second mod file beside a mod that runs does not
  count as off.
- Loader: a DLL whose export table does not read, such as a mod's own helper,
  no longer takes its folder's mod slot or shows as a mod.
- Mods screen: without icons, the gear reads "Settings" only where its page
  shows a setting; in another's world a mod with only secret settings shows
  "Key bindings".
- Loader: a mod DLL whose manifest does not parse is unloaded.
- Arguments from the interface that do not decode answer with the action's
  usage instead of "You may not do that." (#1094).
- `Action::admins` holds beside an `Action::allow` set before or after it;
  before, the later call replaced the earlier one (#1094).
- Loader: a run from a control or panel dropped for its rate, its bounds or
  an unknown mod id now answers the player instead of saying nothing (#1094).
- Loader: a chat command of a mod that is off answers that the action is not
  available, as a control does, instead of vanishing (#1094).
- A one-line reply that ends in a line break shows as a notice without it
  (#1094).
- The example mod `you.trail` gives its quest torch once per player: it keeps a mark in its world data, so a repeated `QuestCompleted` gives no second torch, and a request that gave nothing tries again at the next completion.
- The book's quest reward handler, in Rust and in Luau, keeps the same mark per player.
- Refuse a `content::rebuild` that a served resource patch asks for its own key, on the thread that builds it, with an error; it waited on its own build and hung the game (#1089).
- Forget a hosted world's item data, scene markers, map frame, fog of war copy and deaths not yet raised when the hosted game ends, so the next world a client hosts starts from its own (#1089).
- Write the item data a mod sets in its `ShutdownStarted` handler of a hosted game; it was lost (#1089).
- Forget the build refusals told to players and the console's waiting lines and placed pieces when a hosted game ends, so the next world a client hosts starts without them (#1099).
- Drop the notices a server sent for the client's next step when the client changes servers or its hosted game ends, so they no longer show in the next game (#1097).
- Forget the players' settings rates and the lobby a client's hosted game published into when that game ends (#1097).
- Answer a game event handler registered after the loader sealed them with `TOO_LATE`; one that raced the seal was dropped with `OK` (#1097).
- Log the problems of a world's recipe rules each time a world loads, also when the world before it had the same ones.
- Forget the knowledge changes waiting for accounts, the revokes not yet raised, the last knowledge update seen and the knowledge guard's refusal count when a client's hosted game ends, so the next world a client hosts starts from its own (#1093).
- Answer a skill check, comfort or experience filter registered after the loader sealed them with `TOO_LATE`; one that raced the seal was dropped with `OK` (#1093).
- Forget a widget demo opening that no frame drew yet, with the place it was asked from, when a client changes servers or its hosted game ends; a new demo drops the last demo's dialog answer and map marker, and its HUD samples leave the HUD when the demo turns off (#1098).
- Forget the mods' clock speed factors, their base caps and a pending altar zone resize when a hosted game ends, and a world's kept game settings even when their world events are off, so the next world a client hosts starts from its own mods (#1095).

## [1.0.0-alpha.15] - 2026-11-14

### Added

- `Load::on_every_client_raw_game_event`, and in Luau
  `enshwick.on_client_game_type`, for the events of the client's own world
  (#1081).
- Observe client-world events through raw or generated typed handlers, without claiming persistent UI selection state (#1078).
- Append ABI 11.28 client subscriptions and model their independent delivery and per-mod limits in the fake host (#1078).
- Copy client events under a separate loader batch and fuse with bounded copying and traversal (#1078).
- `world`: `World::set_level`, `set_experience` and `add_experience` write
  a player's level and experience in the server's next level step, as the
  game raises levels: a set level starts empty with what the game asks of
  it and raises no level-up event, given experience levels up as a kill's
  does, and skill points follow the level; Luau `enshwick.world` (#1036).
- `world`: `World::revive` stands a dead character up where it lies with
  the health asked, kept between 1 and its maximum; a living character is
  refused (#1036).
- `effects`: `Effects::drop_items` drops a stack of new items on the
  ground as one pickup any player can take, with a level and a rarity
  (`ItemDrop`); Luau `enshwick.effects.drop_items` (#1036).
- `abi`: `HostApi::progress_write` and `HostApi::drop_items`, ABI 11.24,
  with `DropRequest` and the `PROGRESS_*` values (#1036).
- `test`: `Installed::progress_writes` and `Installed::drops` list the
  writes and drops a mod asked the fake host for (#1036).
- `actions`: `Arg::item` and `Value::Item`. A window lists the game's
  vanilla items by the names the player's own game shows, with a search,
  and sends the picked item's GUID; a name several items share is followed
  by each one's debug name. A typed line takes a debug name, GUID, content
  id or shown name. The server refuses an item its game does not know before
  the handler runs. Luau `enshwick.actions.item` (#1033).
- `actions`: a window opens an optional argument's field with its default
  and runs while only optional fields are empty, and shows an action's
  group over it. The sheet carries both in new line kinds, which an older
  client skips (`Entry::group`, `ArgView::default`) (#1033).
- `content`: `Vanilla::items` lists the items with their name tags and
  reads each tag once; `vanilla::items` no longer reads the archive on each
  call, and an item registry that does not read yet is read again later
  (#1033).
- book: the ABI test coverage chapter lists how each `HostApi` entry is
  tested on the fake host, on a server copy and in game; a test fails when
  an entry is missing from it (#1035).
- `abi`: `HostApi::resource_buffer`, ABI 11.20, lends a resource patch
  bytes for its output that the loader owns: the game's first build keeps
  the last patch's output for the process, and the loader frees every other
  output. `ResourcePatchFn` still takes bytes of the patch's own, which stay
  for the process (#1006).
- `test`: `Installed::kept_outputs` counts the patch outputs the fake host
  got as a patch's own bytes rather than in a buffer it lent (#1006).
- `quests`: `Load::quests` reads every quest and lore page of the journal
  as the game built it, mods' included, with their steps, queries and
  rewards (`Quests::all`, `quest`, `pages`), and where a player or the
  world stands in each quest (`Quests::state`, `world_state`); Luau
  `enshwick.quests` (#1015).
- `abi`: `HostApi::game_query`, ABI 11.21, answers whether one of the
  game's queries holds for a player or the world, as the game reads it
  when it pays a quest (#1015).
- `content`: `KnowledgeTest::Equals`, `Below`, `HasFlag`, `Holds` and
  `Fails`, `KnowledgeQuery::not` and `KnowledgeQuery::game` with
  `GameQuery`, so a step, page or skill node tests a count exactly, below
  a count, any of a set of flags, or one of the game's queries;
  `KnowledgeTest::Unknown` marks a form enshwick does not read, and a
  quest step reads as unknown when its knowledge cannot be read (#1015).
- `test`: `Installed::set_game_queries` sets the fake host's answers to
  game queries (#1015).
- `actions`: `Actions::show` and `Actions::close` show, update and close a
  `Window` of lines, rows with buttons (`Row`) and whole actions on
  players' clients, where the loader draws it with the game's widgets, so
  a mod of side server needs only Enshwick on the client. The server
  renders it for each player in their language, only for players who may
  run every action it names, in hosted and single-player games as on a
  dedicated server. Each player keeps the window shown to them, so two
  players may hold different windows under one id; Luau `actions:show` and
  `actions:close` (#1022).
- `actions`: `Arg::text` and `Value::Text`, a line of free text of at most
  `MAX_TEXT` (256) bytes without control characters. A console or command
  line gives the last text argument the rest of the line and an earlier
  one a word or a quoted run; Luau `enshwick.actions.text` (#1022).
- `actions`: `Action::known` names up to `MAX_KNOWN` accounts a mod knows
  while they are offline, so player arguments and lists offer them and a
  typed name finds them; Luau `known` (#1022).
- `abi`: `HostApi::action_window` and `ActionCall::WINDOW`, ABI 11.22,
  show or close a mod's window on players' clients and ask the mod for it
  as each player sees it (#1022).
- `test`: `Installed::carried_windows` reads the windows a player's client
  holds after the mod's shows and closes (#1022).
- `actions`: `Action::group` names the group an action's line stands
  under in the help of a typed line, and `help <action>` answers an
  action's usage and the text of `Action::help`; Luau `group` (#1027).
- `actions`: `Arg::optional(default)` lets a typed line leave out the last
  arguments of an action, each taking its default. A text or a player
  before them takes the rest of the line up to the words that read as the
  optional arguments, so `give Ann Stone Axe` gives one and
  `give Ann Stone Axe 5` gives five; the help shows such an argument in
  square brackets, and a run from the interface that leaves values out at
  the end takes the defaults too; Luau `arg:optional(value)` (#1027).
- `actions`: `Action::with_self` offers the player who looks at an action
  among its players, first in a list and in a player argument's picker;
  Luau `with_self` (#1027).
- `actions`: `Actions::update` puts a window in place of the one of its id
  only on the clients that still show it and opens it for no one, and
  `Actions::on_closed` tells the mod when a client closed a window, let
  its oldest go for a ninth, or its player left, and when a window closed
  there because it rendered nothing for the player; the mod forgets such a
  window by itself; Luau
  `actions:update` and `actions:on_closed` (#1027).
- `abi`: ABI 11.23. `ActionCall::word` is the word that named the mod in a
  typed line, so its help and refusals name the command as typed;
  `ActionCall::WINDOW_CLOSED` tells a mod that a client closed its window
  or a player left; `HostApi::action_window` takes 2 as `close`
  (`WINDOW_UPDATE`, beside `WINDOW_SHOW` and `WINDOW_CLOSE`) for an update
  only where the window shows, which a loader before it answers with
  `Status::BAD_ARGS` (#1027).
- `content`: `vanilla::item_by_display_name` finds a vanilla item by the
  name the game shows, in any language it ships and whatever the case,
  with the names that look like it when none matches; `vanilla::items`
  lists every item with its debug name and the tag of its shown name, and
  `vanilla::recipes` every recipe with its debug name and the item it
  makes; Luau `enshwick.content.item_by_display_name`, `items` and
  `recipes`. The names come from the game's texts, which only a client's
  archive holds: the lookup answers `Unreadable` on a dedicated server
  (#1027).
- `test`: `FakeHost::later_mod_commands` adds a mod loaded after the one
  under test, `FakeHost::vanilla_item_names` gives vanilla items the tags
  of their names, and `Installed::close_window` and
  `Installed::player_left` close a window as a client does and make a
  player leave (#1027).
- `inventory`: `Inventories::give_what_fits` gives as many of a count of
  items as the inventory has room for and tells the caller how many were
  not given and the request's outcome, for a mod that gives its own
  quest's items on `QuestCompleted`;
  Luau `enshwick.inventory.give_what_fits` (#1028).
- `content`: `journal::lore_category` names the game's 13 lore categories
  by their cards' texts, for `NewJournalPage::category`; behind the
  `unstable` feature until a mod's page is seen on its card (#1028).
- `test`: `LORE_CATEGORY`, the category of the fake journal's one lore
  page; `FakeHost::inventory_requests`, the inventory preset with what a
  request needs to run (#1028).
- `abi`: `HostApi::language_of`, ABI 11.27 (#1067).
- Loader: the server gives each player's language, as their game named it
  when they joined, to `HostApi::language_of` (#1067).
- Loader: `i18n::language()` gives the language of the player whose
  character placed or removed the building while a mod handles
  `BuildingPlaced` or `BuildingRemoved` (#1067).
- `test`: `FakeHost::player_language`, read by `World::language_of` and by
  a building event of that player's character (#1067).
- `test`: `FakeHost::pack` names a data pack's side, by which the fake
  refuses the pack's rates, live changes, crafting props and net channels
  as the loader does; a handle neither the mod's nor named counts as a
  pack of side server (#1067).
- `abi`: `HostApi::config_set`, `server_stop`, `fog_uncover` and
  `content_name`, ABI 11.26 (#1068).
- Loader: a mod writes a value of its own world settings, a secret too,
  through the console's checks; the log never shows a secret's value
  (#1068).
- Loader: a mod stops a dedicated server through the game's own Ctrl+C
  path, found by the engine route `server.console_handler` on every kept
  server build (#1068).
- Loader: the server sends a circle of a player's fog of war to uncover to
  the loader on the player's client, which hands it to the game's reveal
  (#1068).
- Loader: the item picker of an action's item argument lists the items
  mods serve, by the names their texts give (#1068).
- `test`: `FakeHost::declared_content`, `Installed::settings_text`,
  `Installed::stop_asked` and `Installed::fog_uncovers` (#1068).
- `abi`: `Event::PROGRESS_WRITTEN` and `ProgressWriteData`, ABI 11.25.
  After the level step, the mod that asked for a level or experience write
  hears whether it was applied, with the level and experience it left, or
  why it was dropped (#1064).
- Loader: error code E1010 names a loader feature that turned itself off
  while the game ran; the log line, the status summary and the Mods screen
  name the feature (#1062).

### Changed

- `Load::on_client_raw_game_event` and `EventType::on_client` need the
  `unstable` feature (#1081).
- A client game event subscription takes 0 for every type and has no cap per
  mod (#1081).
- **Breaking:** internals that were public only for the API's own crates
  are out of a mod's reach: `Host::install`, `Host::scope`,
  `schedule::Scheduler::get` and `run_due`, `ecs::ComponentType::read` and
  `game_events::CraftRecipeEvent::new`. They were hidden and never part of
  the API (#1047).
- A misspelt name gets its suggestions by one rule in a data pack's
  problems, a vanilla lookup and the loader's recipe file: names that start
  with what was typed, then names that hold it, then names within a third
  of its length in edits, at least one, ignoring case, five at most (#1047).
- The loader, `enshwick-gamedata` and the API take locks under one poison
  policy, `enshwick-base`'s; the loader writes a poisoned lock's place to
  its own log as before (#1047).
- The crates behind the facade, the macros among them, sit in
  `crates/internal/`, and the loader, its stub and the Luau runtime in
  `crates/runtime/`; package names stay (#1047).
- **Breaking:** the API's functions outside `Load` that took the mod's
  loader take `&impl Loading` or `&mut impl Loading`, which `Load`
  implements, so a mod passes its `Load` as before: `ecs::Ecs::resolve`,
  `ComponentType::resolve`, `Components::resolve`, `Worlds::resolve`,
  `Attributes::resolve`, `game_events::EventType::field` and
  `inherited_field`, `config::TableConfig::on_change` and
  `script::GameEventKind::subscribe`. `Loading` is new, sealed, at the root
  (#1046).
- The world domain (`world`, `map`, `altars`, `buffs`, `daytime`,
  `game_settings`, `terrain`, `voxels`, `weather`, `WorldError` and the
  typed handles of `typed`) is the internal crate `enshwick-world`, between
  `enshwick-content` and `enshwick-core`; every path stays (#1050).
- **Breaking:** the world domain's functions outside `Load` that took the
  mod's loader take `&impl Loading` or `&mut impl Loading`, so a mod passes
  its `Load` as before: `world::WritableType::resolve` and `field`, and
  `resolve`, `on` and `serve` of `typed::ComponentType`, `EventType` and
  `ResourceType` (#1050).
- The inventory domain (`inventory`, `items`, `item_data`, `entity_data`,
  `affixes`, `stats`, `damage`, `effects`, `survivors` and `loot`) is the
  internal crate `enshwick-inventory`, between `enshwick-world` and
  `enshwick-core`; every path stays (#1052).
- **Breaking:** `loot::Containers::resolve` takes `&mut impl Loading`, so a
  mod passes its `Load` as before (#1052).
- The ui domain (`ui` and `sound`) is the internal crate `enshwick-ui`,
  between `enshwick-actions` and `enshwick-core`, and the packs domain
  (`packs`) the internal crate `enshwick-packs` above it; `enshwick-core`
  keeps only `Load` and the script binding's namespace lists, and every
  path stays (#1055).
- The actions domain (`actions`, `chat`, `commands`, `console`,
  `controls`, `input`, `interactions` and `vetoes`) is the internal crate
  `enshwick-actions`, between `enshwick-knowledge` and `enshwick-core`;
  every path stays (#1054).
- The knowledge domain (`knowledge`, `progress`, `quests` and `rewards`) is
  the internal crate `enshwick-knowledge`, between `enshwick-inventory` and
  `enshwick-core`; every path stays (#1053).
- **Breaking:** `script::Bound::resolve` takes `&mut impl Loading` instead
  of `&mut Load`, so each domain's crate implements `Bound` beside its own
  types (#1053).
- The content domain (`content`, `rates`, and the shape samples of the
  generated `typed` items) is the internal crate
  `enshwick-content`, between `enshwick-base` and `enshwick-core`; every
  path stays, and the Luau definitions list `typed` after `content`
  (#1049).
- What every domain of the API shares is the internal crate
  `enshwick-base` below `enshwick-core`; every path stays (#1046).
- `content`: **breaking.** A resource key comes from its type:
  `types::ITEM_INFO.key(guid)` (`ResourceType::key`) replaces
  `guid.key(types::ITEM_INFO)` and `id.key(..)`, which are gone; a content
  id passes `id.guid()` (#1044).
- `script`: **breaking.** `Result<T, script::Error>` answers a callback for
  every `T` a script can pass (`FromScript`), not only game data; a return
  that is not a `T` is the error. `Namespace` is `Copy` (#1044).
- `actions`: **breaking.** `sheet::Entry` has the field `group` and
  `sheet::ArgView` the field `default`, so a struct literal of either names
  them or ends in `..Default::default()`. An optional item, like an
  optional text, must be an action's last argument, and takes the rest of a
  typed line (#1033).
- `commands`: **breaking.** A mod's command is named after its id, the
  part after the author: `you.admin-tools` gets `/admin-tools`.
  `Actions::commands` takes only the alias, in Rust and in Luau, and
  `HostApi::commands` keeps its `name` parameter, which the loader no
  longer reads. An alias goes to the first mod that asks for it; a later
  mod keeps its full name, and the log and the Mods screen name both mods
  once. An alias is never another mod's id or name, so a mod's full name
  always reaches it, and a name that is another mod's whole id stays that
  mod's. A mod built before ABI 11.23 whose alias is not shorter than the
  name in its id runs its commands by that name alone instead of failing
  its init. `CommandSet::alias` is an `Option`, and
  `FakeHost::other_mod_commands` takes the mod's id and alias (#1027).
- `actions`: the help of a typed line names the mod and the command as
  typed, then lists one line for each action the caller may run, under the
  groups the mod names. An unknown action is refused with the closest ids
  the caller may run and how to list them all (#1027).
- `commands`: the refusal of a command typed in chat goes into that
  player's chat instead of a notice, and a reply of more than 16 lines
  reaches the chat whole while replies to typed commands fill at most half
  of the lines waiting to be posted (#1027).
- `content`: the names `VanillaError::Unknown` and its like suggest are
  those that start with or hold what was asked, then those within a third
  of its length in edits (#1027).
- `content`: a builder of `Load::serve`, and the loader's own patches,
  build into a lent buffer, so `Host::served_resource`,
  `Host::served_value`, Luau `enshwick.resources.served_value` and each
  rebuild free what they build instead of keeping every patch's output for
  the process (#1006).
- `content`: a served resource whose build read another served key, such
  as an item `Load::rekey_item` re-keys, is built again whenever that key
  is rebuilt, so a re-keyed item follows a world's changed values of
  its new item; the loader keeps its base for it (#1006).
- `content`: one patch per resource serves all of a mod's knowledge
  entries, and one all of its quests, journal pages and quest changes, so
  100 entries and 50 quests build the knowledge in 4,464 bytes and 0.40 ms
  instead of 321,536 bytes and 85 ms, and the journal in 6,000 bytes and
  0.46 ms instead of 62,056 bytes and 20.5 ms; a change that fails is
  logged and left out, and the rest are made (#1015).
- `actions`: a console or command line reads a run in double quotes as
  one value (#1022).
- `packs`: a misspelt or unknown field in a pack's data is named with the
  fields its place takes and the one it is near, such as
  ``unknown field `cout`, expected `item` or `count`; near: count``, with
  its file, line and column, where a gift, a value, a scale or a
  dependency used to answer that the data matched no variant of an
  untagged enum (#1017).
- `rewards`: `Give::Items`, and an item gift of a pack's `rewards.toml`,
  gives as many items as fit and logs how many did not, or why none were
  given, where a full inventory got none (#1028).
- `content`: **Breaking.** `Load::add_journal_page` refuses a page whose
  `category` is not one of the game's own lore categories and names the
  categories of the running game: the journal has a card only for those
  and dropped any other page without a word. It needs the `unstable`
  feature until a mod's page is seen on its card (#1028).
- The book's new chapter "Performance" gives what Rust, C, C++ and Luau
  mods cost at run time, with each measured cost and its source; the Luau
  chapter says a script runs in an interpreter (#1034).
- The book says Enshwick supports the latest game version, and the alpha
  release notes name only the game version an alpha was checked against; the
  repository has a name policy, `NAME-POLICY.md` (#1034).
- The value types the API's layers share and the generated typed layer are
  now the internal crates `enshwick-values` and `enshwick-typed`, which
  `enshwick` re-exports under its own paths: a mod still depends on
  `enshwick` alone and names every item as before. In docs built with
  `docsrs`, the `unstable` badge no longer shows on the script impls of
  types that derive `Script` (#1038).
- The ABI types and the game memory reads and writes are now the internal
  crate `enshwick-abi`, which `enshwick` re-exports as `enshwick::abi` and
  `enshwick::raw`: a mod still depends on `enshwick` alone and names every
  item as before, and `enshwick.h` is unchanged (#1039).
- Every other module, from `Load` to the fake host, now lives in the
  internal crate `enshwick-core`; `enshwick` is a facade that re-exports
  each at its own path and keeps the crate docs, the macros' docs and the
  features. A mod still depends on `enshwick` alone and names every item as
  before (#1040).
- `packs::schemas`: a description in a pack file's JSON Schema leaves out the
  hidden lines of its examples, as the API docs do, so an editor no longer
  shows lines such as `# Ok::<(), PackError>(())` (#1040).
- The fake host now lives in the internal crate `enshwick-fake`, which
  `enshwick` re-exports as `enshwick::test` behind its `test` feature: a
  mod's tests still turn that feature on and name every item as before, and
  a build without it holds no test support (#1041).
- The loader, `enshwick-luau`, `enshwick-gamedata` and `cargo-enshwick`
  depend on the internal crates `enshwick-core` and `enshwick-abi` instead
  of `enshwick`, so a change to `enshwick` alone no longer rebuilds them;
  mods still depend on `enshwick` alone (#1043).
- Luau: a call into the API with a record, string or function argument
  costs less: a record's fields are read by interned names, a `&str`
  parameter's text lands in a buffer the runtime keeps, and a function
  argument is one allocation (#1063).
- Luau: a function the API hands a script raises its error as
  `function: <error>`, as its argument errors already did (#1063).
- Loader: the item drop's pickup is read on a thread of its own as the
  server starts, before its world loads, so the first drop no longer holds
  a server frame; only a drop asked for during that read, about a tenth of
  a second, waits for the rest of it (#1064).
- Loader: served resources and mod textures each arm all their hooks or
  none; the key listing belongs to mod templates, so a fault in the
  textures leaves served templates listed (#1076).
- Loader: the knowledge guard checks the game's code at its site before it
  hooks it (#1076).
- Loader: the damage filters arm at all nine sites or none, also when one
  site fails while the hooks arm, and a hit no filter or stat factor watches
  is no longer read; stat factors on hits need only the hit site (#1069).
- Loader: a build without the equipment system turns off only the item
  equips, not the item use filters and events (#1069).
- Loader: inventory requests already queued when inventory requests turn
  off are answered as unavailable at the next step, not timed out 30 s
  later (#1069).
- Loader: the main menu's Enshwick line and both menus' Mods entries turn
  off with their parts, at their hooks too (#1072).

### Fixed

- Test fake: `Load::on_survivor_status` answers as the loader does. It is
  missing off the client, refused only while another mod holds the merge,
  accepted again for the mod that holds it, and too late after init (#1065).
- Loader: while a hosted game starts, and after it ends until its server is
  torn down, the events of its server's world no longer reach the client's
  handlers (#1081).
- Loader: the client's notices are raised before its world's events move,
  also while client game events are off, and never reach the client's
  handlers as game events (#1081).
- Loader: on a build without the event stream layout, a client lists client
  game events as off when a mod subscribed to them (#1081).
- A client game event subscription on a dedicated server answers without an
  error and is not kept, so a `both` mod no longer turns off there (#1081).
- The loader and the fake host refuse a game event subscription outside the
  mod's init (#1081).
- Loader: a crash line names the module a fault lies in when no mod or the
  loader holds the address, and says `the game itself crashed` only when it
  searched the whole stack and found no mod's or loader's code, in a module's
  code; an overflowed stack, a deeper one or a fault in generated code says
  so instead of blaming the game; the next start's warning and the
  status summary open such a crash with `the game crashed in the last
  session`. Under Wine 11 every server stop writes one, after the save
  (#1029).
- `content`: a served read of a changed vanilla resource whose every patch
  fails reads it as the archive has it, instead of failing as missing
  (#1006).
- `HostApi::resource_served` keeps no bytes for a call that only asks the
  length, and answers no retry from bytes kept before a build began on that
  thread, so a later read there no longer gets stale bytes (#1006).
- `files`: `write_atomically` keeps the `.bak` when another writer replaces
  the file while the backup is linked, which Linux answers as not found,
  and waits up to about a second per step, not 50 ms, for a file that is held
  (#1025).
- `actions`: a run naming an account no one online or known has is
  answered "That player is no longer here." instead of with its account
  key (#1022).
- Mods screen: each mod is one row with its plain name as the title, its
  version and credits on one dimmed line, and a small Settings button at
  the row's right instead of a button across the window; a thin line parts
  the mods. A game build without the row frame stacks the row's parts
  (#1023).
- Mods screen: a mod's key bindings sit on its own settings page, after
  the world's settings, and say that they belong to the player on this
  computer; the Controls button and its page for every mod are gone. Back
  ends a key capture before it leaves the page (#1023).
- Mods screen: a text setting draws as an input box with its text at the
  left and an outline while it has the caret, and an integer setting's
  slider shows no decimals (#1023).
- Mods screen: what is off shows in red: a mod's off reason, each feature
  that is off, the loader's parts off and the features this game build
  lacks. A world store whose file does not read has its own line in the
  player's language, with the mod, the store, the file and the parser's
  words last (#1023).
- Chat: a line a client sends with a type other than typed text or an
  emote is dropped with a debug log line, instead of showing as an empty
  line under the player's name; emotes keep their look, pass the chat
  filters like typed text and are heard as `ChatKind::Emote` (#1023).
- Mods screen: a mod that is off or waiting says so in words under its
  name, not by colour alone; a key capture ends when a text setting takes
  the caret; key bindings page on a game build without the scroll area
  (#1023).
- Mods screen: a mod the loader did not start, such as one whose required
  mod is missing, shows as off with the reason in the player's language,
  and the main menu line and the chat line at world load count it as off
  (#1032).
- Mods screen: a mod's name is the row's title; one dimmed line under it
  holds the version and authors; the licence, homepage and extension points
  are on the mod's page. Each row has two small buttons at its right, the
  game's own: an info button that opens the mod's page and, under it, a gear
  for a mod with settings or key bindings here. A game build where the icons
  do not read shows the buttons as text (#1032).
- Interface: two dropdowns with the same label and number of options, such
  as two player arguments of one window, open alone instead of together
  (#1032).
- `content`: the docs of `QuestReward`, `NewQuest` and `Load::add_quest`
  no longer say the game pays a quest's items: it gives the experience and
  only draws the item (#1028).
- `loader`: a knowledge query the game's wrapper leaves unanswered reads as
  missing, where it read as false (#1028).
- A data pack with `side = "both"` declares a live change of a field
  players' games read and a rate clients count, as a mod of that side does
  (#1067).
- The loader no longer logs a selection of a mod that is off as changing
  vanilla items, nor counts its items as changed, nor warns per item for
  its fields (#1067).
- Loader: a language a client names for its action replies counts only
  when the game knows it, and every reader of a player's language sees the
  same one; a building event of a player whose game runs no Enshwick reads
  the fallback, also in a hosted game (#1067).
- `test`: the fake keeps the reader's language around a nested event and
  puts it back after a panic, as the loader does (#1067).
- An item argument's GUID is checked exactly for a mod's item too: a GUID
  that only shares a mod item's game id is refused before the handler runs
  (#1068).
- Loader: level and experience writes still waiting when a hosted game
  ends are dropped with it, and their mods hear so; none applies to a
  character of the next game (#1064).
- Docs: the script impls of the API's types show the `unstable` badge again
  on docs.rs (#1077).
- Test fake: `Knowledge::grant`, `grant_world`, `revoke`, `revoke_world`,
  `grant_account` and `revoke_account` answer as the loader does. An unknown
  id or a change of the wrong kind is refused, and so is an account change
  of a world id, a change on the world of a character's id, and a flag past
  the 32 a value holds or, in a grant, outside the flags the id lists
  (#1077).
- Loader: the interaction filters arm all their hooks or none; when one of
  them, such as the base stock, does not link on a build, every filter is
  off and the Mods screen says why, instead of the rest running without it
  (#1070).
- Loader: these parts are listed off on the Mods screen and in the status
  summary when the game build lacks what they need, where only the log
  named them before: chat lines, chat lines to one player, interaction
  filters, prop removal by transactions, craft filters, mod control keys
  and the controls that follow game actions (#1070).
- Loader: a panic while screening a craft request turns off only the craft
  filters (#1070).
- Loader: the status summary and the Mods screen list each base feature a
  game build or the game's Steam library turns off, not only the log: game
  event delivery, world keys, the own channel to other machines, the join
  check, the join dialog hold, the join check's kicks, the hosted lobby and
  the mod set advertisement (#1074).
- Loader: a panic in the hosted lobby or the mod set advertisement turns
  that feature off and lists it, where before it was only logged (#1074).
- Loader: a panic in the join check turns it off for the rest of the game
  and lists it; before, that join went on unchecked and the next join was
  checked again (#1074).
- Loader: once the join check is off, a join it lets through shows the
  game's own "could not join" dialog again (#1074).
- Loader: on a build without the event stream layout, a client still gets
  its server's notices and frees what it handed the game (#1074).
- Loader: the altars, the altar zone checks, the altar limit, the raised
  altar zones and bases past 16 each arm all their detours or none, and
  every way one of them turns off is listed in the status summary and on
  the Mods screen, not only in the log (#1071).
- Loader: a fault in bases past 16 still frees the windows of bases made
  before it, and an arm that misses one of its hooks writes none of its
  size patches (#1071).
- Loader: altars keep their levels when the range pass's live check fails
  (#1071).
- Loader: the altar zone limit reads as the game's own once the raised
  altar zones turn off, and the game still starts no 17th base from the
  zone list they let grow (#1071).
- Loader: a skipped size patch turns bases past 16 off with all its
  detours, not only by name (#1071).
- Loader: mod texts, mod textures, mod templates, disabled recipes,
  recipe output rates, the knowledge guard, experience filters, and the
  data changes of containers, loot, recipes, crafting
  menu stations and selected items and recipes that a build lacks are
  listed as off on the Mods screen and in the status summary, not only in
  the log (#1076).
- Loader: a panic in the loot rate turns off the loot rate alone, not the
  factors of every game rate (#1076).
- Loader: a stand-in item or the data change of one item, container or
  loot table whose build panics is refused alone and listed as off, where
  before the build was skipped without a word; the others keep their
  changes (#1076).
- Loader: once disabled recipes turn off, the crafting menus and the
  craft veto stop applying the last world's rules (#1076).
- Loader: damage filters, player deaths, item drops, the survivor menu,
  inventory requests and stat maxima that a build lacks are listed as off
  on the Mods screen and in the status summary, not only in the log
  (#1069).
- Loader: a panic in a survivor feature turns off that feature and every
  hook of it, and the other survivor features keep running (#1069).
- Loader: a panic in the HUD or the map markers' work turns off that
  feature and wires the game past its hook; the hook kept running before
  (#1072).
- Loader: map markers a build lacks, and the screen reads, screen
  extensions, open screen names and interaction prompt it lacks while a mod
  reads them, are listed as off on the Mods screen and in the status
  summary, not only in the log (#1072).
- Loader: when the interface or its dialogs turn off, the dialog on screen
  and those waiting show as system message boxes, where they waited for good
  (#1072).
- Loader: when the interface turns off, the menus' Mods entries, the Mods
  screen and the mod control keys turn off with it and are listed off; a
  join refusal no longer goes to a Mods screen that never draws (#1072).
- API: `Ui::set_markers` returns `UiError::Unavailable` while the map
  markers are off, where it reported success (#1072).
- Loader: the HUD stops reading the open screen once a panic turned the
  screen reads off (#1072).
- Loader: the fog of war, its copy, rename filters, chunk events and the
  scene's map markers and frame on a build without their entries show off
  on the Mods screen and in the status summary with the entry they lack,
  not only in the log (#1073).
- Loader: the scene's map markers, the map frame and map marker types
  turn off when their read panics; a scene that lacks its own data, or
  whose read thread does not start, answers missing for that scene only.
  The scene's markers show as world map markers, apart from the
  interface's map markers (#1073).
- Loader: a panic in the fog of war copy turns off the copy alone; the
  uncovers the server asks for run on (#1073).
- Loader: a panic in the time speed link wires the game's speed setter
  past the loader, and `HostApi::set_time_speed` answers
  `Status::MISSING` while the time speed is off (#1073).
- Loader: every world feature arms all its links or none, so a fog of
  war whose reveal fails to link leaves its destroy unpatched (#1073).
- Loader: a feature arms all its detours or none. When one of its links
  fails to link or to arm, its other links are dropped or wired past, and
  once a feature turns off the game runs past every detour of it. A
  feature that turns off logs once and is listed in the status summary and
  on the Mods screen (#1062).
- Loader: a mod's panic whose payload panics again when dropped no longer
  aborts the game from a served call, a point or a detour (#1062).
- Loader: a mod skipped at start for another mod (a requirement, a
  conflict, a cycle) is listed in the status summary and in the console's
  `enshwick mods` with its file and reason, as on the Mods screen (#1066).
- Loader: a second file of a mod id, which was only logged, shows on the
  Mods screen, in the status summary and in `enshwick mods` with its file
  and a reason that says another copy loads instead; it is not counted as
  off while that copy runs (#1066).
- Loader: the Mods screen's icon buttons take the word that picks their
  look from the game build's route instead of a fixed offset; on a build
  where it is not found, or where it or the icon would overlap another
  button field or lie past the part of the config the game takes, they
  show their text (#1066).
- Loader: a row leaves the scrollbar's width free at its right only in a
  list that scrolls, not in one that pages (#1066).

## [1.0.0-alpha.14] - 2026-11-09

### Added

- `content`: `Load::add_experience(NewExperience)` adds an experience value
  of a mod's own, a source and a gain, for a knowledge entry's `experience`
  and a quest's experience reward; `vanilla::experience_values()` lists the
  game's own as `ExperienceBalanceValue`. Luau
  `enshwick.content.add_experience` and
  `enshwick.content.experience_values` mirror them (#1005).
- `actions`: `Actions::commands(name, alias)` names a mod's actions as
  commands, `/<name> <action> <values>` and the same with the alias, which
  run from a player's chat, the server's console and remote consoles with
  the caller's rights; `/<alias> help` lists what the caller may run. A
  word another mod named first turns off only the later mod's commands, and
  a handler that panics during a command or a console line turns off only
  that mod's typed lines, each later one refused saying so. `Via::Chat` and `Via::Remote` tell a handler where a command
  came from (#1009).
- `commands`: `run`, `run_later` and `list` run any mod's command line for
  a remote `Caller` with the permissions it gives, from any thread through
  the mod's scheduler, and list the mods' command sets; Luau
  `enshwick.commands.run` and `list` (#1009).
- `world`: `PlayerPermissions` names all six of the game's user-group
  permissions with their `bit`, and `Player::has` reads them; `Action::needs` limits an action to players holding one, and
  `Actions::rules_changed` carries each player the controls they may run
  after a mod's own rule changed; Luau `needs` and `actions:rules_changed`
  (#1009).
- `effects`: `Effects::teleport_player` and `teleport_player_to` move a
  connected player's character to a position or beside another player
  (#1009).
- `abi`: `HostApi::commands`, `run_command`, `command_list` and
  `actions_changed` with `ActionCall::CHAT` and `REMOTE`, as ABI 11.19. A
  run's answer crosses as an `ActionReply` struct, through the appended
  `ActionCall::reply` and from `run_command`, and `command_list` writes
  headed `CommandInfo` entries, so no caller parses text; a mod built for
  an older minor still answers in the old text form (#1009).
- `test`: `Installed::type_in_chat`, `Installed::rules_changed` and
  `FakeHost::other_mod_commands` (#1009).
- `packs`: `pack.toml` declares a Luau mod's own extension points under
  `[[point]]` (`PackPoint`, `PackPointField`, `PointLayout`, `PointSlot`),
  laid out and hashed as `#[point]` lays out a struct, and `exports` takes
  `point:<name>` of a declared point; Luau
  `enshwick.points.define_point(name)` defines one, whose
  `decide(input, answer)` runs other mods' links. Unstable
  `Load::define_described_point` and `DescribedOwnedPoint` define a point
  from its description and ask it with bytes at any address (#989).
- `test`: `Installed::set_log_level(level)` changes the level of every
  handle without its own, as an edit of `enshwick.toml` would (#993).
- `test`: `FakeHost::entity_tags()` reflects a tag container whose one
  field is a `BlobArray`, named by `TAG_CONTAINER`, and
  `FakeHost::tagged(entity, count, held)` gives an entity one, cut short
  when `held` is shorter than `count` (#1004).
- `typed`: `ComponentType::read` and Luau `component_type` read a live
  component's `BlobArray`, `BlobString`, `BlobOptional` and `BlobVariant`
  fields, such as `RandomSpawner.spawnEntries`, from the template's set-up
  data that follows the component, after the loader checks that the memory
  is read-only; a blob past it fails that read, naming the field, and such
  a component does not write. Only a type with a designer data field, at
  any depth, or a kind the API does not know, still does not resolve.
  `HostApi::read_only`, ABI 11.16 (#994).
- `content`: `Host::served_resource(key)` and `Host::served_value(key)`
  read a resource as the game's first read would build it now, a served
  key with every mod's patches; Luau `enshwick.resources.served_value`.
  `HostApi::resource_served` and `Status::BUILDING`, ABI 11.17 (#998).
- `ui`: `Frame::input_hint(action, label)` with the `typed` feature, and
  Luau `frame:input_hint`, draw the key the player bound to a game action
  as the game's own prompts draw it, following rebinds.
  `UiWidget::INPUT_HINT`, ABI 11.18 (#1002).
- `ui`: unstable `Load::extend_screen_for(screen, edge, hosts, draw)` adds
  a panel that shows only while the open screen's host was made from one
  of `hosts`, such as the mod's own survivor kind;
  `Frame::screen_host_template` and `Frame::screen_host_position` read the
  host's template and where it stands. Luau `extend_screen_for`,
  `frame:screen_host_template()` and `frame:screen_host_position()`.
  `UiExtension.hosts`, `UiFrame.screen_host_template` and
  `UiFrame.screen_host_position`, ABI 11.18 (#1002).
- `test`: `Installed::game_action` and `Installed::read_screen_host` set
  the game actions the fake build names and the screen host's template and
  position (#1002).
- The loader finds its entries in the game's code as the executable on disk
  holds it, relocated, so another program's hooks no longer hide them. It
  writes no hook over a function whose bytes no longer read as shipped: only
  what needs that hook turns off, and the log, the Mods screen and the chat
  line a joining player reads name the DLL the function's jump leads into
  (#1014).

### Changed

- `effects`: `Effects::teleport` and `Teleport` are stable, out of the
  `unstable` feature (#1009).
- The server's console holds every permission the game has, not only kick
  and ban (#1009).
- `typed`: a read with blob fields costs about 0.8 µs instead of about
  0.8 ms on the game's template set-up data: the loader remembers each
  thread's private read-only runs of 16 MiB or more until the world goes
  away, and `HostApi::read_only` may answer from one (#999).
- `sound`: a container added with the `Ui` scene plays from no place in
  the world (#1002).
- `sound`: **Breaking.** `Load::add_sound` refuses a WAV file whose header
  claims more samples than the file holds, and a client step that fails
  before it serves the file no longer counts it against `MAX_MOD_BYTES`;
  the unreachable `MAX_SECONDS` limit and its constant are removed (#1002).
- `ui`: frames read no screen host while the player is in the world with
  no window open, the build tools included (#1002).
- `test`: `Installed::host_screen` with another host forgets the template
  read for the one before, as a new host reads none until a step does
  (#1002).
- `content`: `Load::rekey_item(old, new)` and Luau
  `enshwick.content.rekey_item` read `new` as served at each build of
  `old`, so other mods' changes of `new`, a mod's own item included, reach
  `old`, and two items re-keyed to each other swap (#998).
- `script`: **Breaking.** `Callback::call`, `Function::call`,
  `InitFunction::call`, `Opened::call` and `Handle::call` take
  `&mut [Value]`; a choice and a union's variant without a value cross as
  `Value::Name`; an `Arc` of an `Object` crosses as its own handle. A Luau
  damage filter allocates nothing per hit once warm (#989).
- The loader runs each mid-function hook handler, the pacing waits among
  them, as its mod: a crash there names the mod, and with diagnostics on
  the status report times them as "mid hooks", at about 4 ns a handler
  (#993).
- A data pack's log level check reads a word kept by its handle, with no
  lock or hash: about 1.7 ns instead of 6.9 ns (#993).
- The book's chapter "How ids are namespaced" states the id rule for every
  kind a mod declares, and every chapter that names an id links it;
  `cargo xtask check` holds the link. "The life of a mod" states the load
  order and the reasons the loader skips a mod when it resolves (#1010).
- The loader's parts that write game memory read their found offsets on one
  live object before their first write in a game process, through reads
  that cannot fault: knowledge grants, altar ranges, Quick Stash, game
  settings changes, save holds, weather changes, inventory requests and the
  base grouping. A part whose object does not hold turns off alone, with
  one warning naming the build, the entry and what did not hold, on the
  Mods screen and in the status summary; its calls, save holds and queued
  inventory requests then answer as unavailable. An object the game has not
  made yet refuses the call as missing and is checked again on the next.
  An entry whose engine route takes a value outside its range is missing,
  and the loader says it "is outside its range" (#982).

### Fixed

- `enshwick.h` compiles as C++: the `template` parameter of
  `HostApi::config_schema` is `defaults`, which leaves the layout as it was,
  and `cargo xtask check` holds the layout in C++20 too.
  `examples/hello-c` holds a C++ mod beside the C one (#1008).
- `typed`: `ComponentType::resolve` and Luau `component_type` refuse a
  component whose `BlobVariant` field may hold a type derived from its
  inner one with a designer data field, naming the field through the
  derived type's qualified name between the field names; before, it
  resolved and read that field's heap pointer as data. A read of a
  `BlobVariant` that holds a type neither its inner one nor derived from
  it fails, naming both (#1004).
- Host calls that copy bytes to a mod refuse data past 4 GiB instead of
  writing past the mod's buffer (#998).
- The fake host's build of a served resource skips a failed patch and
  builds the rest, as the loader does (#998).
- `actions`: a server sends a joining player only the controls of a server
  mod whose action that player may run, by the action's `allow` or
  `admins`, and sends them again when the server changes the player's
  permissions; before, every player saw every such key (#988).
- The loader's release check on a stable loader reads the repository's tags
  instead of the newest twenty releases, so a newer stable release is found
  however many releases follow it (#988).
- The loader's own log level, and a data pack's, follow each edit of
  `enshwick.toml`; packs no longer subscribe to
  `Event::LOADER_SETTINGS_CHANGED`, so the loader refreshes them itself
  (#993).
- `log`: a data pack's log check reads its own level from an atomic the pack
  keeps and asks the loader again when the loader's settings change (#983).
- `test`: the fake host runs every callback a mod or data pack registered as
  its owner, as the loader does; `Installed::set_pack_log_level` sets a
  pack's level in the fake (#983).
- `test`: the fake host refuses `subscribe`, `subscribe_tick`,
  `subscribe_event` and `define_event` after init with `TOO_LATE`, before it
  reads their arguments, as the loader does, so a mod's test fails where the
  game would (#1014).
- A data pack's log level keeps no memory for a handle past about a million,
  and a log line reached again while a call site's lock is held takes the
  shared state instead of waiting on that lock (#1014).
- A mid-function hook finds its owner's data pack once when the hooks arm,
  not on every hit (#1014).

## [1.0.0-alpha.13] - 2026-11-07

### Added

- `sound`: `SoundContainerId` and `ui::Frame::play` play any sound container
  the client's archive holds as an interface sound and refuse a GUID it
  lacks; `Load::change_sound` and `SoundChange` change a vanilla container's
  volume, pitch, randomness, distances, looping and priority within bounds,
  in load order on the client; unstable `Load::add_sound` and `NewSound` add
  a 16-bit PCM WAV at 48000 Hz from the mod's folder as a streamed
  uncompressed sound and a container that plays it; `sounds.toml` in data
  packs; Luau `frame:play`, `enshwick.sound.change` and `enshwick.sound.add`.
  `UiWidget::PLAY` and `UiWidget::sound`, ABI 11.14 (#977).
- `interactions`: unstable `Load::interaction_targets` and `Targets::target`
  read the entity a player's prompt offers in the server's world; Luau
  `enshwick.interactions.target` (#977).
- `input`: unstable `Input::local_held` reads the gameplay controls a
  client's own player holds; Luau `enshwick.input.local_held`.
  `HostApi::local_held`, ABI 11.14 (#977).
- `ui`: unstable `Frame::prompt` and `Prompt` read the title and verb of
  the player's interaction prompt; `Frame::screen_host` and
  `ScreenChanged::host` name the client-world entity the open screen
  belongs to; Luau `frame:prompt()`, `frame:screen_host()` and
  `change.host`. `UiFrame::prompt_title`, `prompt_verb` and `screen_host`,
  ABI 11.14 (#977).
- `map`: unstable `Load::on_fog_uncovered` and `FogOfWarUncovered` tell a
  client mod at most once a second where and how much fog of war its player
  uncovered; Luau `enshwick.map.on_fog_uncovered`. `FogInfo::uncovered` and
  its window fields, ABI 11.14 (#977).
- `content`: Luau `enshwick.content.item_id` takes a GUID, such as
  `enshwick.content.item` gives for a vanilla item, as well as a content id,
  and `enshwick.content.recipe_id` gives a recipe's id the same way, as
  `ItemId::from_guid` and `RecipeId::from_guid` do in Rust (#986).
- `altars`: `Load::limit_altar_level(kind, max_level)`, unstable, gives a
  Flame Altar kind a maximum level below the game's own: a craft filter of
  the mod refuses, on the server, the vanilla altar upgrade recipes that
  start at that level or above at the kind's altars, so the altar keeps its
  level and the player the items; the Flame's own upgrades stay allowed;
  Luau `enshwick.altars.limit_altar_level`. The fake host's
  `upgrade_recipes` puts upgrade recipes of given workshops and levels in its
  recipe registry (#978).
- `events`: `TerrainPageLoaded` and `TerrainPageUnloaded` tell a mod, after
  the step, when the dedicated server loads a page of the finest voxels
  into memory or drops it, 128 m a side on server 26430253, with or
  without players near; a mod that keeps edits outside the bases writes
  them again when a page loads. Luau: `enshwick.on("TerrainPageLoaded")`.
  `Event::TERRAIN_PAGE_LOADED`, `Event::TERRAIN_PAGE_UNLOADED` and
  `TerrainPageData`, ABI 11.15 (#984).
- `content`: `Load::rekey_item(old, new)` and `enshwick.content.rekey_item`
  take an item the mod added with `add_item` before the call as `new`: `old`
  is served with that item's data, cloned from its base item with its name,
  tooltip lines and icon; an item with a meter re-keys only an item with an
  entity of its own (#972).
- `test`: `FakeHost::pack_log_level(pack, level)` sets one data pack's log
  level (#972).
- `actions`: `Actions::control(id, key)` puts a declared action without
  arguments on a key in one call: a control of the same name that runs the
  action at each press, labelled with the action's label in each player's
  language, offered to joining clients by a mod of side server; Luau
  `actions:control(id, key)`. The fake host's `controls()` lists a label in
  its language from the texts the mod handed over, as the Controls page
  does (#970).
- `voxels`: `Load::on_voxels_changed` hears every write of the server's
  world voxels after the step, a player's digging and building, the game's
  own and the terrain edits and transactions of mods, as a `VoxelEdit`: its
  `EditSource` (`Game`, `ThisMod` or `OtherMod`), the box the game wrote
  and each `VoxelChange`,
  the voxel's place before and after. A mod keeps edits the save drops by
  storing them and writing them back with `write_voxels`, and skips its
  own replay. Luau reaches it as `enshwick.voxels.on_voxels_changed`.
  `Event::VOXELS_CHANGED`, `VoxelEditData` and `VoxelChange`, ABI 11.12.
  The fake host raises edits with `voxels_changed`, and a transaction's
  voxel writes and their undo as the mod's own, brick by brick (#963).
- `Control::runs(action)` (unstable): a control runs the mod's own action on
  the server, for the player, each time it fires on a client; the server
  checks who may run it and shows the reply as a notice. The server sends
  the controls of a mod of side `server` that run an action to each client
  with Enshwick that joins: the Controls page lists them under the mod's
  name in the player's language, the player may change their keys in
  `mod-controls.toml`, and a press runs the action on the server, so a
  server-only mod offers its actions in every game, hosted and single player
  included. Luau: the control's `runs` field. `ControlSpec::action`,
  ABI 11.11 (#964).
- `input` (unstable): `Load::input` and `Input::held(player)` read the game
  actions a player holds this step in the server's world, also for a player
  without Enshwick, as an `InputMask` (`contains(GameAction)`, `iter`,
  `bits`); the running build's reflection names each bit. Luau:
  `enshwick.input.held(entity)`, the list of the held actions' game names
  (#957).
- `Frame::open_screen` says which of the game's screens (`HudScreenType`)
  the player has open in a frame, and `Load::on_screen_changed` hears each
  change as a `ScreenChanged`, both client only; `HudScreenType::ALL` and
  `from_name`. Luau: `frame:open_screen()` and
  `enshwick.ui.on_screen_changed`. `UiFrame::hud_screen`, ABI 11.10 (#957).
- A build filter refuses with a reason the builder reads:
  `BuildVerdict::RefuseBecause` (`BuildVerdict::refuse_because`), a key of
  the mod's texts or plain words. A client running the mod shows it under
  the build cursor; the server sends it once as a notice, at most once a
  second per player. `Load::on_build` takes any answer that turns into a
  `BuildVerdict`, `bool` included; a Luau filter returns a string to refuse
  with that reason. `BuildCheck::reason`, ABI 11.10 (#957).
- Player actions name the object they act on: `Actions::run_at` with an
  `ActionTarget` (the server's entity, a position, or both), which the
  handler reads in `Ask::target` and `Request::target` once the server
  checked it: a named entity must exist there and gives its own position,
  and the object must stand within 12 metres of the player; Luau `actions:run_at`, `ask:target()` and `request:target()`.
  `HostApi::run_action_at` and `ActionCall::target`, ABI 11.10 (#957).
- `Load::on_waypoint` hears a player's waypoint set, moved or cleared
  (`WaypointChanged`), and `Load::on_ping` each ping (`MapPinged`), on the
  server, a place outside the map's frame left out; Luau
  `enshwick.map.on_waypoint` and `on_ping` (#957).
- `content::knowledge`, `content::journal`, `content::skills` and
  `content::removal` (behind `typed`), in Rust and Luau: mods add knowledge
  entries of the world or of each player with skill points and experience;
  quests of steps on knowledge with rewards, lore pages, changes of vanilla
  quests and a player's quest progression; skill nodes copied from vanilla
  ones within the room a player's save keeps, and perks; and take vanilla
  items, workshops and loot tables out of play, or serve a vanilla item with
  another's data under its own id, while every held stack survives (#960).
- The example `you.trail`, a Luau mod with a quest, a lore page and a skill
  node (#960).
- Luau mods reach the typed API (`typed`): `enshwick.typed.component_type`,
  `event_type` and `resource_type` open a generated component, event or
  resource by its id, such as `ecs.Health`, at start, with
  `ComponentType:read` and `write`, `EventType:on`, and `ResourceType:key`,
  `game_value` and `serve`. A value is a table by the generated item's Rust
  names, an enum constant its variant's name or `{ Other = <name or number> }`,
  read and written through the generated Rust item. Every generated struct
  and enum carries its script description (#940).
- The Mods screen says when a newer Enshwick release exists: one dimmed
  line with its version and the address of its release page. The loader
  asks GitHub once per start on a thread of its own, with a 5-second limit
  per step; it downloads nothing, a dedicated server only logs it, and a
  prerelease counts only while the running loader is one. `release_check =
  false` in `enshwick.toml` turns the check off (#943).
- `Load::add_weather_phenomenon` (behind `typed`) adds a copy of one of the
  game's weather phenomena under the mod's content id, with its own
  probability, duration, radius, strength and effect (`NewPhenomenon`,
  `PhenomenonChange`), in its original's weather layer or another, and
  `Load::change_weather_phenomenon` changes the game's own; mods apply in
  load order. Clients draw weather from their own copy, so such a mod runs
  on clients too. Luau reaches both through `enshwick.weather` (#936).
- `Front::phenomenon` names the phenomenon of a weather front, and
  `Load::on_front` tells a mod when a front starts and ends
  (`FrontChanged`), also as `enshwick.weather.on_front`.
  `WeatherFront::phenomenon`, ABI 11.6 (#936).
- `chat`: `Load::on_chat` filters what players type on the server, after
  the chat mute: a filter keeps, drops or rewrites a line (`ChatVerdict`,
  an empty rewrite drops it), filters chain in load order, and a filter that panics turns off alone.
  `Load::on_chat_said` hears every line that reaches the chat as a
  `ChatLine`, a player's lines at most eight a second. Luau reaches them as
  `enshwick.chat.on_chat` and `enshwick.chat.on_chat_said`.
  `HostApi::chat_filter`, `Event::CHAT_SAID`, `ChatLine` and `ChatRewrite`,
  ABI 11.6. The fake host runs a player's line through the chat with `say`
  (#936).
- `WorldSaving` is raised when a save of the world begins, before
  `WorldSaved`; `World::save_info` reads the save on disk as a `SaveInfo`
  (its `WorldGuid`, time, size and backups); `World::hold_saves` holds the
  world's saves while any running mod holds them, until the game a client
  hosts ends; `World::save` is refused meanwhile. Luau reaches them through `enshwick.world`.
  `Event::WORLD_SAVING`, `HostApi::save_info` and `hold_saves`, and
  `SaveInfo`, ABI 11.6. The fake host sets the save with `set_save_info`
  and reports holds with `saves_held` (#936).
- `Spawn::do_not_save` spawns an entity the world's save leaves out, as the
  game's own passing animals. `SpawnRequest::flags` and
  `SpawnRequest::DO_NOT_SAVE`, ABI 11.6 (#936).
- `World::set_saved` keeps a live entity a mod spawned or placed out of the
  world's saves, or puts it back, through the game's own `DoNotSave`
  commands, from the next step on; vanilla entities are refused. Luau
  reaches it as `enshwick.world.set_saved`. `HostApi::set_saved`, ABI 11.9;
  the fake host reports the entities left out with `unsaved` (#961).
- `items::Kind::Consumed`: every item filter hears a use once all of them
  allowed it, the place to count uses or reward one. `ItemAction::CONSUMED`,
  ABI 11.7; the fake host's `item_action` follows an allowed use with it;
  a pack binds it with the `consumed` key of an item's `on` table (#945).
- Luau mods reach player actions, controls and the interface with the Rust
  names. `enshwick.actions.actions(texts)` returns `Actions`, whose `add`
  takes an action as a table of the builder's fields, with `allow`, `at` and
  `per_player` as functions, and whose `run` asks the server from a client.
  A handler gets the `Request` as an object and answers
  `enshwick.actions.done` or `refused`. `enshwick.ui` has `on_frame`,
  `on_hud`, `extend_screen`, `dialog`, `set_markers`, `clear_markers` and
  `map_marker_types`. A frame and a HUD are objects lent to the callback, the
  same one each frame. Widgets, dialogs and markers are tables, and
  `toggle`, `slider` and `dropdown` take their value and return it (#947).
- `script::Class::lent` makes the class of an object a hook lends a script's
  function for one call, so a runtime hands the function the same script
  object on every call. A Luau script that keeps it past the call gets an
  error from it, never the next call's value (#947).
- `content::templates`: `Load::add_template` copies one of the game's entity
  templates under the mod's content id, and `Load::change_template` changes
  one of the game's own, by `ComponentChange`s that set, edit or remove a
  component (by its generated type with `typed`), in memory and in load
  order. The loader lists the templates mods serve to the game's template
  registry on the server and the client, so a copy spawns and places like
  the game's own, and lists a removed mod's copies as the vanilla template
  they were made from, so a world's placed copies still load. Workshops and
  item meters are templates made this way.
  Luau reaches both through `enshwick.content` (#952).
- `content::props`: `Load::add_prop` adds a prop type, an item that places a
  copy of a vanilla prop's template, with a copy of its recipe for the build
  menu, and optionally a crafting prop that the named recipes require. The
  loader gives each crafting prop the next bit of the game's 64-bit crafting
  prop mask, which all mods share, and refuses one past the last.
  `HostApi::crafting_prop`, ABI 11.8 (#952).
- `content::enemies` (behind `typed`): `Load::add_enemy` copies a vanilla
  enemy with its own level, health, damage, faction, arsenal and boss mark;
  `Load::add_arsenal` and `Load::change_arsenal` make and change arsenals
  from the game's attacks and behaviours. `vanilla::enemy` and
  `vanilla::template` name the game's enemies and templates; a Rust mod's
  first such call after `init` logs a warning, as it reads every
  template's name on the calling thread (#952).
- `content::spawns` (behind `typed`): `Load::add_spawn_entry` adds a
  template to the game's random spawners, by spawner or wherever a template
  spawns already, and `Load::change_spawner` changes their counts and
  timeouts (#952).
- `altars::kinds`: `Load::add_flame_altar` adds a kind of Flame Altar, a
  prop copied from the vanilla altar whose altars take zones of their own
  per level through the altar zone filter chain. `Altar::template` names an
  altar's kind (#952).

### Changed

- `typed`: `enshwick.typed` values cross into Luau and back through one walk
  over a static shape of each generated type instead of compiled conversions
  per type, taking and refusing what the Rust item does; the release loader
  shrinks from 29.8 MB to 15.9 MB. The rows of `typed::NAMED` hold the shape
  and give `check` and `to_script`; the script types are `typed::SCRIPT_TYPES`
  (#986).
- `typed`: a component type with a field whose data lies outside the
  component, such as a `BlobArray`, or of a kind this API does not know,
  does not resolve for live reads and writes; the refusal names the field
  (#986).
- `actions`: `Load::actions` hands its texts to the loader once, beneath the
  texts the mod hands itself, before or after; a runs-control's label reads
  from them in each player's language with the usual fallback, and a key both
  give reads as the mod handed it (#978).
- Every book chapter reads in sentences of at most 25 words with at most
  two code spans, 20 words on average. Long runs of names became lists and
  tables, and every fact and code example stayed (#976).
- The crate root and the book say a mod depends on an alpha's tag from
  git, as `cargo enshwick new` writes it, since alphas are not on crates.io
  (#979).
- The crate's description, README and root docs, and the book's introduction,
  describe Enshwick as the modding framework and API for Enshrouded, with its
  mod loader (#968).
- The book leads from the smallest mod to the hardest parts. It opens with
  Hello, world, the smallest data pack, Luau script and Rust mod, and the
  tutorial Your first real mod. Everyday tasks, game systems, mods working
  together and reaching into the game follow, then shipping, concepts and
  reference. Every chapter keeps its address. Settings, Hooks and Luau mods
  read with shorter sentences and one topic per paragraph (#967).
- The entity calls tell a call this process cannot make apart from an
  entity that is gone: `World::destroy`, `World::set_saved`,
  `Effects::teleport` and the component writes (`World::update`, `set` and
  the stat setters) fail with `WorldError::Missing` where no server runs, as
  on a client in another player's game, or on a build without their
  commands, and keep `WorldError::Gone` for an entity not in the world.
  `WorldError::Missing` reads "not available here, or on this loader or game
  build". The fake host answers the same, and `FakeHost::without_entity_commands`
  plays a build without the commands. `Status::UNAVAILABLE`, ABI 11.13
  (#969).
- `ui::HudScreenType`, its `ALL` and the screen names the fake host checks
  extensions against come from the game's reflection: `cargo enshwick
  generate` writes them from the game's `HudScreenType`, so a new build's
  screens need no hand change (#969).
- A save hold no longer outlasts a shutdown: as a dedicated server or a
  hosted game shuts down, every `World::hold_saves` hold lets go and the
  final save runs, and the log names each mod that held saves and for how
  long. A mod that holds saves inside its `ShutdownStarted` handler refuses
  the final save; a hold asked for after that handler is not taken. Once
  saves stay held for 10 minutes, the log and a notice to each administrator
  online warn, again every 10 minutes. The fake loader's
  `Installed::shut_down` shuts down the same way (#965).
- **Breaking:** item meters and workshops are made through
  `content::templates`, so `content::items::MeterLayout`,
  `clone_meter_template`, `list_meter_template`,
  `content::workshops::clone_template` and `list_template` are gone,
  `TEMPLATE_COLLECTION` moved to `content::templates`, and `WorkshopLayout`
  lost its `crafting`, `interaction` and `client` fields (#952).
- **Breaking:** the fake loader's `Installed::build` returns
  `Result<(), Option<String>>`, the refusing filter's reason if any, in
  place of a `bool`; a Luau build filter's answer is typed `any`, and a value
  other than nil, a boolean or a string refuses (#957).
- `abi::ActionTarget::read` reads the object a run names as the loaders
  take it; `run_action_at` refuses a target whose header is too short with
  `BAD_ARGS`, where it ran the action without the object (#957).
- The ABI is 11.10: mods built for 11.9 and older load as before (#957).
- With developer tools on, the loader logs once when the map's marker list
  has no room for a mod's markers, with how many it left out, where it dropped them silently
  (#957).
- The loader finds every game build the same way, a new one too: by the
  anchors of `enshwick-gamedata` carried by their code patterns, then the
  engine routes. It reads no per-build table at run time, and an entry
  whose route finds nothing and that no anchor holds counts as missing.
  The start line, the status report and every feature-off line name the
  build by its side, Steam build, game version and executable.
  `build_patterns = false` keeps vanilla a build that no compatibility
  report of the release covers, and `BuildInfo::table` is `EXACT` on a
  build where nothing is missing, `PATTERNS` otherwise (#951).
- **Breaking:** a Luau mod declares a control with
  `enshwick.controls.control(control, on)`, as `Load::control` does, in
  place of `controls.declare`: the control is a table of the builder's
  fields, a key its text, such as `"Shift+E"`, and the handler gets the
  `Fired` fields as a table. `enshwick.controls.parse` and `from_bits` make
  a key, and `bits`, `code`, `modifiers` and `is_mouse` read one.
  `controls::Controls` is gone, and the namespace is `controls::ControlFns`
  (#947).
- A Luau damage filter keeps one damage object from hit to hit, so a hit no
  longer copies the damage into a new object or makes a new Luau object.
  That cuts a hit from 9 allocations to 7 (#947).
- The fake host refuses subscriptions to events the loader never raises, as
  the loader does (#936).
- A game build without its own table where the engine routes and the
  newest table's patterns find every entry runs without a warning: the log
  says so at info, with no E1005 and no player message; E1005 stays for a
  build where entries are missing. Mods still see such a build's table as
  carried by patterns (#946).
- Bases past 16 needs the client's create, destroy, size and base id list
  only on a client, so a server table needs no rows for them, and sizes a
  create an engine route found by the image's function table (#946).
- The join check, the join dialog hold, the event loop's waits and the
  workshop limit lift work on a symbol an engine route found and checked
  when no table pins it: the route's match stands for the pinned bytes,
  the division's span ends with its function, and the stop block ends at
  its jump to the next recipe or its padding (#946). A wait is hooked only
  where the code from the division multiplies by the time left and keeps
  it up to the wait, so a moved register leaves the wait unhooked instead
  of giving a wrong time left (#946).
- **Breaking:** `script::Field::ty` is no longer `const`: a field gives its
  type when asked, so a game type may hold itself (#940).
- A Luau mod's `u64` or `i64`, such as a key, takes a whole number up to
  2^53 as well as its decimal digits (#940).
- A control fires when its key goes down with at least its modifiers held,
  so a control on `G` fires while the player sprints with Shift; of the
  controls on one key, only those with the most of the held modifiers fire,
  so `Shift+G` still beats `G`, and `Shift+G` and `Ctrl+G` both fire with
  Shift and Ctrl held. A held combination that cannot be bound, such as
  Alt+F4, fires nothing. A control stays down until the key that brought it
  down goes up, and a modifier pressed or let go meanwhile fires nothing.
  The fake host's `keys` holds the modifiers of all the keys it is given
  together, as a keyboard does (#942).
- **Breaking:** the Mods screen shows no player actions: a mod offers them
  through its own controls and panels, and the console runs them as
  before. The client no longer asks the server for action sheets, and the
  reply to a run reaches the player as one notice with all its lines, or as
  a chat line where the client takes no notices (#950).
- `Weather::set` with a `lasting` over `MAX_RESTORED_REMAINING`, 30
  minutes, logs a warning: a save keeps a front only while it has that much
  left, so a longer front lasts only until the world next loads (#952).

### Fixed

- `abi`: `ChunkData` and `Event::CHUNK_LOADED` and `CHUNK_UNLOADED` say they
  name chunks of the world's entities, never of its terrain's voxels (#977).
- `events`: `ChunkLoaded` and `ChunkUnloaded` say they follow the chunks of
  the world's entities, which load only near players; the terrain's voxels
  load and unload without them and raise no event (#978).
- The loader calls no `init` of a mod already turned off before its turn,
  as `ready` skips it (#979).
- A data pack acts as itself everywhere the loader's copy of the API runs
  it: a thread the API spawns for it (the world store's write), its log
  level from `enshwick.toml`, each `info_once!` and `warn_every!` site, and
  under `FakeHost` its event, tick, game event, mod event, frame and HUD
  callbacks. A callback of the loader or a mod DLL that runs inside a pack's
  call no longer runs as the pack (#972).
- The terrain docs said the save keeps every terrain edit; it keeps one
  only inside a base, a Flame Altar's building zone (#963).
- A recipe rule a mod sets during init is kept until the loader resolves the
  recipe layout, where the loader refused it (#960).
- `Load::export_dir` and `enshwick.export_dir` name the folder
  `export/<id>/` by the mod id, which the loader lists for the mod's folder
  in `mods/`, where before they took the folder's name; a folder the loader
  lists no mod in has no export folder (#969).
- A world's saved weather fronts keep their phenomenon when the mods that
  add phenomena change: the loader writes the phenomena's GUIDs beside the
  save and gives each restored front its phenomenon's new place, where
  before a front could load as another phenomenon. A save from before the
  loader kept them frees only the fronts outside their layer's
  phenomena (#952).
- A mod item's meter lives: its template is registered with the game, where
  before the entity of a given item read as gone (#952).
- The workshop of `Load::add_workshop` places and spawns like the game's
  own: its template is registered with the game (#952).
- A data pack's code runs as the pack: its init, resource builders and
  callbacks log in its own log, read its own settings and turn the pack off
  when they panic or fail, where before they went out as the loader, a
  builder's warnings were lost and a panicking pack stayed on (#958).
- The book says what a pack's chest slots do: they reach every chest of that
  kind each time a world loads, chests placed before the pack too, and
  removing the pack loses no item, since the game gives a chest saved with
  more slots than its kind now has 128 slots (#958).
- A client joins a dedicated server again in the same game process: the
  loader closes its own socket of the last game before it opens one for
  the next, where before every join after the first was kicked for a
  missing hello (#953).
- A data pack names a vanilla item by its debug name in the running game,
  as `cargo enshwick pack check` allows; before, the loader read packs as if
  no game data were at hand and refused such a line (#953).
- `items = "backpacks"` (`Items::Backpacks`) picks the game's backpacks;
  before, it picked none (#953).
- `items::Kind::Consumed` (`ItemAction::CONSUMED`), and with it a use reward
  (`Action::Consume`, a pack's `consume` reward), comes once the game took
  the used item from its slot, within 5 seconds of the use, and never for a
  use the game refuses, such as a healing potion at full health, nor for
  one whose player does anything else before then, so a stack dragged or
  stashed out of its slot pays no reward. The fake
  host's `Installed::refused_use` plays such a use (#953).
- Text settings on the Mods screen take typing on client builds 26320373
  and 26430625: the loader finds the text field's kept-state key, which
  changes with each build, through an engine route (#950).
- A text the loader draws on the game's screens or a map marker label, such
  as an off reason with a Windows path, shows each backslash and the letter
  after it (#950).
- A dialog shows its title and message, and a notice its text, where the
  game turns a text tag into text: the loader answers its own tags in the
  game's text format too, not only in its text lookup (#950).
- A data pack, Luau scripts included, draws its windows, HUD and screen
  panels: their callbacks draw under the pack's own handle, which the
  loader takes, not the loader's (#950).
- A dropdown shows its options under its row and takes a pick; the game's
  own list opened under the loader's windows (#950).
- The host of a game opens no socket to its own player, which it reaches
  in process (#950).
- An action's handler, `allow`, `at` or `per_player` may add an action with
  `Actions::add`; before, the call deadlocked the thread (#947).
- A use reward (`Action::Consume`, a pack's `consume` reward) follows only
  a use every item filter allowed: a later filter's refusal no longer gives
  it (#945).
- Item filters and holds screen a player from the step after they join and
  from the first steps after a world loads, not only every 30 steps (#945).
- A craft reward pays each unit of a request to the player who asked,
  within two server steps of the request, instead of any request of the
  last 30 seconds (#945).
- A pack recipe whose `like` names a recipe instead of the item it makes is
  refused at its line by `cargo enshwick pack check` and at load; the line
  that turns a mod off for a served resource names the resource (#945).
- A crash report puts each hook a mod writes into the game's code down to
  that mod, also when two hooks lie close together or a jump ends just
  before an unreadable page (#945).
- A world a client hosts from Steam saves has its save information, GUID
  record and mod folders beside its save in Steam's `remote/` folder, as a
  local world does; before, they sat in the game folder and every autosave
  logged a warning (#955). Such a world starts from its mods' defaults until
  its `<stem>-mod-settings` and `<stem>-mod-data` folders are moved from the
  game folder to `remote/`. When Steam does not name that folder, the world
  has no mod folders rather than shared ones in the game folder.

## [1.0.0-alpha.12] - 2026-11-05

### Added

- `Load::extend_screen` adds a panel at an `Edge` of one of the game's
  screens, a `ui::HudScreenType` such as `StorageChest`, filled with the
  widgets of `Frame` once per frame while the player has that screen open.
  The loader draws it in a window of its own above the game's screen and
  never changes the screen's layout. `HostApi::ui_extension` and
  `UiExtension`, ABI 11.4. The fake host draws a screen's panels with
  `draw_screen`. The example mod `you.chest-panel` adds one to the storage
  chest screen (#933).
- Luau links an interaction filter with
  `enshwick.interactions.on_interaction`, whose `Interaction` is a table
  and whose kind an `InteractionKind` name (#933).
- `items` (unstable) lets a mod hear each player's use, trash, equip,
  unequip, pickup and placement of an item in the server's world, with
  `Load::on_item` for one item and kind and `Load::on_item_action` for all,
  and refuse a use, trash, equip or unequip the game's own way.
  `HostApi::item_filter` and `ItemAction`, ABI 11.5. Luau reaches them as
  `items.on_item` and `items.on_item_action`, and `content.item_id` gives
  the item id of a content id. An item's `on` table in `items.toml` binds
  its actions to global functions of the pack's `main.luau`. The fake host
  hands actions to the filters with `item_action` (#935).
- `rewards` (unstable) declares rewards for actions, with `Load::add_reward`:
  a craft, a level, a join, a loot, a quest, an item's use or pickup gives
  items, experience, a knowledge entry or a buff, every time, once per
  player, daily or once per world, at a chance; who got a limited reward is
  kept in the world's data. `Load::on_reward` holds a grant back and
  `Rewards` grants and gives from code. A pack declares them in
  `rewards.toml` (#935).
- A drop's chance in `loot.toml`, and a reward's chance, item count and
  experience in `rewards.toml`, may name a setting of `pack.toml`, which
  `Load::add_pack` declares as the mod's settings; each world's value takes
  effect as its settings arrive (#935).

- `controls` lets a mod declare controls: a name, a label, a default and a
  second `Key` (a scan code with exact modifiers, or a mouse button), the
  phases it fires on and a hold time, with `Load::control`. The client
  fires them only while its player is in the world with no window open, a
  building tool in hand included, and never takes the key from the game; a
  control linked to a `GameAction` fires on the server, after the step, for
  the player whose action fired, also without Enshwick on their client.
  Players rebind them on the Mods screen's
  Controls page, which captures the next key and warns when two controls
  share one, and the keys they change live in `mod-controls.toml` in the
  game's folder. `Actions::run` sends the server a player action from a
  control. `HostApi::control` and `run_action`, ABI 11.3. Luau declares
  them with `controls.declare`. The fake host reads keys on a client with
  `keys`, looks at a player's game actions with `game_actions` and takes the
  player's keys with `FakeHost::bind` (#930).
- `typed`, behind the `typed` feature, which turns on `unstable`: a typed
  item for every component, event and resource the game reflects (648, 128
  and 211 on server build 479) and every type they reach, generated from the
  game's reflection and read and written by field name through the
  `resources` codec. `ComponentType`, `EventType` and `ResourceType` resolve
  an item on the running build and check its shape, every nested array and
  optional included, so a type a game update changed turns off alone with
  the build named; they read and write a component, handle an event, read a
  game resource and serve a changed one in load order. The book's chapter on
  the game's own types shows each, and a concepts chapter explains what each
  kind of game update does (#931).
- Luau reaches the Rust API: each public module is a table of `enshwick`
  with the Rust names, a call a Rust mod makes on `Load` at init runs while
  `main.luau` starts, a Rust handle is a Luau object with its methods, and a
  hook or filter takes a function that returns the changed value. Altars,
  stats and the fog of war open only when a script asks at start, as a Rust
  mod does in `init`. A test
  holds every public function to its Luau mirror or a row of the book's
  table of what differs. `#[derive(Script)]` takes `#[script(name = "...")]`
  for a type whose name another module's type has (#928).
- `Load::export_dir` names `export/<folder>/` in the game folder, after the
  mod's folder in `mods/`, where a mod
  writes files for tools outside the game, and a script writes them with
  `enshwick.files.write_atomically`; `Relock::try_relock` takes a lock no one
  holds, also after a panic (#928).
- `resources` reads any game resource as typed values and writes it back:
  `Registry::game` holds every reflected type of the running build (names,
  hashes, layout, fields, constants, attributes), `Registry::decode` and
  `encode` turn a resource's bytes into a `Value` tree and back, keeping the
  bytes of what did not change, and `Host::resource_keys`, `content_hashes`,
  `game_content`, `game_value`, `serve_content` and `game_version` list and
  read the archive. `Load::serve_new` serves a new resource from a value
  alone. `crc32`, `crc64`, `Guid::NIL` and the content-hash form of a GUID
  join `fnv1a32`. `HostApi::resource_keys`, `content_hashes`, `types` and
  `game_version`, ABI 11.2 (#925).
- Luau reaches all of it as `enshwick.resources`, with values as plain
  tables, an absent optional in a list as `resources.none()`, and bytes as
  buffers;
  `enshwick.mods` names the running mods, the side, whether the game hosts
  the server (`hosting`) and the files of the mod's own folder; a patch that
  fails is logged and serves its base. `icons::encode_png` writes PNG
  (#925).
- `altars::set_base_cap` caps the bases of the world that runs below the
  mod's `Load::request_base_limits`, so a mod asks for its most at init and
  sets each world's cap from its settings; each call replaces the mod's own
  cap, the lowest of every mod holds, below 16 is refused, and
  `altars::base_limit` reads the capped bases. Behind `unstable`;
  `HostApi::set_base_cap`, ABI 11.1 (#923).
- Every loader error code and every question of "The game won't start" has
  its text in Ukrainian too, so the documentation site has its error pages at
  `/uk/errors/<code>/` (#927).

### Changed

- The loader ships as alphas, GitHub prereleases tagged `v1.0.0-alpha.N`
  whose notes list the supported game builds and what changed, in place of
  the rolling `dev` prerelease, which no longer follows `main` (#937).
- A Luau mod's runtime lives for the mod's life, so a function it hands the
  API, such as a resource patch, runs after start; `HostApi::serve_resource`
  says that several mods' patches on one key chain in load order (#925).

- **Breaking:** disabled recipes live only in each world's
  `<stem>-mod-settings/enshwick/recipes.toml`, written from the template as
  the world first loads; `mod-configs/enshwick.recipes.toml` is gone, the
  loader no longer makes `mod-configs/` and logs once at start that an old
  one is not read, and the console's `enshwick recipes disable|enable`
  answers that a world must run while none does. The console's `entity` and
  `placed` answers, the craft refusal log and container slot changes name
  the game's items and recipes as `enshrouded:<debug name>` with their
  number (#923).

- **Breaking:** the loader keeps few files of its own. Every log is in
  `logs/`, one file per source and run, `logs/<source>_<date>_<time>.log`,
  the newest 10 of each source kept and a new file past 8 MiB; the lines
  from before the log opens, the stub's too, open the loader's file, and
  `logs/start.log` stays only when the loader did not start; a crash goes to
  the loader's file and `logs/enshwick-crash_<date>_<time>.log`. `all.log`,
  `status.log`, the periodic summaries and `report.md` are gone; the
  console's `enshwick status` writes the summary into the loader's log. The
  loader's settings are `enshwick.toml` in the game folder, written with
  every key commented out, with `log_level`, `log_levels`, `diagnostics`,
  `diagnostics_timing` and `build_patterns`; `status_minutes`, `actions_key`
  (F7 is fixed), `language` (the console answers in English), `allowlist`,
  `motd` and `knowledge_guard` (the guard always enforces) are gone.
  `require_enshwick` is a world rule in
  `<stem>-mod-settings/enshwick/enshwick.toml`, read as the world loads. The
  allowlist with `World::set_allowlisted` and `World::allowlisted`
  (`HostApi::allowlist_set`, `allowlist_has`), offline bans, the message of
  the day, the console's `kick`, `ban`, `unban`, `give`, `give-to`, `spawn`,
  `teleport` and `allowlist` tools and the command file are gone; the
  console reads its input only. `World::account_action` refuses a kick or a
  ban of an account not online, and chat mutes belong to the world, in
  `<stem>-mod-data/enshwick/muted.txt`, `Missing` while no world runs;
  ABI 11.0 (#921).
- **Breaking:** the game's names read as full ids where a person reads or
  writes them: `enshrouded:<debug name>` in recipe files, the console and
  logs, and `mods::GAME_ID`; a bare debug name in a recipe file is a
  problem that says how to write it (#921).
- **Breaking:** two settings types of one crate that write one file fail the
  build, naming the file and pointing at both types, and a group's type is
  declared `#[enshwick::config(group)]` (#921).
- **Breaking:** a mod's side is `server` or `both`: the `client` side, the
  `join` flag (`ManifestFlags::JOIN`, `ModEntry::join`, a pack's `join`) and
  the relations `recommends` and `replaces` (`Relation::{RECOMMENDS,
  REPLACES}`, `mods::replaced`, `HostApi::replaced`, `ModInfo::replaced_by`,
  the lock's `[[replaced]]`) are gone. Every running mod of side `both`
  counts in the join check, and only such a mod opens message channels. A
  client turns its mods the joined world does not run off for that world and
  back on before the next; a data pack stays off until the game restarts.
  After a refused join or a kick for its mods, the client lists every mod
  that differs in the main menu, by id with the needed and the installed
  version. Servers no longer advertise `enshwick.page.*` or `enshwick.name.*`,
  and `mods::join_missing` carries ids and versions alone. The join timers
  `join_hello_seconds` and `join_note_seconds` are gone, fixed at 30 and 10
  seconds; ABI 10.0 (#919).
- **Breaking:** settings exist only per world. Each settings type writes
  `<stem>-mod-settings/<mod>/<file>.toml`, `settings.toml` unless
  `#[enshwick::config(file = "name")]` names another; the loader writes it
  from the type as a world loads, adds the keys a newer type has and removes
  the ones it lacks, with one log line each and one `.bak`. A value that does
  not read, or sits outside its choices, takes its default and a range
  clamps, each with a log line; a `validate` refusal keeps the values in
  force; settings never turn a mod off. `Load::on_settings` hands a type's
  values over at init (the defaults) and as each world loads;
  `Load::on_settings_change` also follows changes while it runs. A client in
  another's world runs on every non-secret setting its server sends after
  the hello. `Load::config`, `apply_config`, `on_config_change`, `Stage`,
  `Scope`, `Field::{stage, scope, synced}`, `Config::{values, merge_values,
  synced, merge_synced}`, `config(default)`, `HostApi::sync`, the
  `enshwick.sync.*` rules, `mod-configs/<id>.toml`, `<id>.next.toml` and the
  text overrides `mod-configs/<id>.texts.toml` are gone. `HostApi::settings`,
  `config_schema` and `config_check` take the file; ABI 9.0 (#917).
- **Breaking:** a world's mod settings live in `<stem>-mod-settings/<mod>/`
  and the data mods write for it in `<stem>-mod-data/<mod>/`, beside its
  save, so copying the save folder moves a world with its mod data. The
  loader's world files (`attachments.bin`, `stats.bin`, `game-settings.toml`,
  `knowledge.toml`, `mods.lock`) are in `<stem>-mod-data/enshwick/` and the
  recipes a world turns off in `<stem>-mod-settings/enshwick/recipes.toml`.
  The loader records each world's GUID from its save in
  `<stem>-mod-data/enshwick/world.toml`; when a new world takes a deleted
  world's save name, both folders are renamed to `<name>.old-<date>-<time>`
  and the world starts from the mods' defaults. `clones.toml`,
  `kept-stacks.toml`, `last-crash.txt` and the `developer-tools` marker are
  in `mods/enshwick/`. `mod-data/` is no longer read, the loader logs one
  line when it is there, and moved worlds are no longer taken over: move a
  world's files by hand (#915).
- **Breaking:** `Load::data_dir` answers the mod's data folder in the world
  that runs, `None` without one, and `World::data_dir` does the same at run
  time; `Load::mod_dir` names the mod's folder in `mods/`, where an
  installation `Hold` now lives. `World::key` is the save's stem, such as
  `world0`. `Store`, `Hold::for_world`, `world_holds`, `held_worlds` and
  `WORLDS_DIR` are gone: a world hold is a `Hold` in the world's data folder.
  The ABI is 8.0, with `HostApi::mod_dir` (#915).
- **Breaking:** each mod lives in a folder of its own, `mods/<mod>/`, and runs
  while that folder is there. In each folder the one DLL with the Enshwick
  exports is the mod; the folder's other DLLs are the mod's own, and a second
  mod DLL there is skipped with both files named. `cargo enshwick install`
  writes `mods/<id>/<package>.dll`. A DLL directly in `mods/`, `mods/chain/`
  and `mods/enshwick/mods.toml` are no longer read, and the loader logs one
  line for each it finds: move each mod into a folder of its own. There is no
  mod list: a mod is turned off by moving its folder out of `mods/`, and a
  link on an extension point can no longer be turned off alone. The stub no
  longer loads other proxies from `mods/chain/` (#913).
- **Breaking:** `mods/enshwick/enshwick.lock` became each world's record,
  `mod-data/enshwick/worlds/<world>/mods.lock`, written at every load of that
  world with each mod's folder, and what changed since the world last loaded
  goes to `loader.log` (#913).
- **Breaking:** an exported `#[enshwick::service]` ships its schema, a
  `[[service]]` table with its name, major, doc and layout hashes and a
  `[[type]]` table of its fields, `extern "system"` functions written as
  `fn(<arguments>) -> <answer>`; `Service::SCHEMA` holds it. A field a
  schema cannot describe fails the build of an exported service. The schema
  format is 3: a mod built with an older release asks for a rebuild (#910).
- **Breaking:** `Installed::start` takes the mod's `enshwick_mod_query`
  first, as `start(enshwick_mod_query, enshwick_mod_init,
  enshwick_mod_ready)`, and reads the manifest before init as the loader
  does: a mod the loader would refuse first, such as a developer mod while
  developer tools are off, is refused without its init running, whatever
  wrote that init. Add `enshwick_mod_query` to every call (#910).
- **Breaking:** every export names its kind: `Manifest::exports`, a pack's
  `exports` and `FakeHost::exports` hold `<kind>:<local name>`, the kind one
  of `point`, `event`, `call`, `service`, `content` and `stat`
  (`schema_section::Kind::ALL`, hidden, which the loader and the fake share). The loader and the fake match kind and name, so
  an exported point opens no content, stat kind or event of the same name;
  content and stat kinds still export their parts. A call, point, service
  or event is exported by `export` on its declaration, as
  `#[enshwick::point(name = "price", export, ..)]`, and ships its schema
  only then; `exports` in `[package.metadata.enshwick]` takes
  `content:<name>` and `stat:<name>` alone. `export` with `of`, or on a full
  name of another mod's id outside a test, fails the build. A dependency's
  stat kind is named `deps::<alias>::stat("<name>")`, which `open_stat`
  checks as a stat; `deps::<alias>::id` checks a content export. Since this changes what
  `Manifest::exports` means, the ABI is 6.0: the loader refuses a mod built
  for 5.x with "rebuild it for Enshwick" and its version. Write each export
  with its kind, move declarations onto `export`, and rebuild every mod
  (#883).
- **Breaking:** `declare_mod!(Type)` takes no `points`, `events` or `calls`
  lists. Each exported `#[point]`, `#[event]` and `#[call]` writes its schema into the DLL's
  `.enshpt` section; the manifest collects them from there at the loader's
  first query, and `cargo enshwick deps` from the DLL file. An exported
  event a schema cannot describe fails the build, as a point or call does
  whether exported or not.
  `enshwick_mod_query` builds the manifest at its first call, returns null
  when that panics, and the manifest lives until `enshwick_mod_shutdown`,
  which frees it. Remove the lists (#868).
- `net::MAX_MESSAGE` is 8192 bytes, up from 4096, and `Channel::send` and
  `broadcast` encode into a stack buffer instead of allocating (#889).
- Channel messages travel on the loader's own channel of the game's
  connection instead of hidden chat lines: reliable and in order, and
  refused when they start like executable code. `SendError::OverRate` also
  means the link to the peer holds too much. A message that starts like
  executable code fails with the new `SendError::LooksLikeCode`, which
  `net::looks_like_code` tells beforehand, and the loader's other refusals
  with `SendError::Refused`. A client and server must both run this loader
  to talk (#885).
- **Breaking:** a mod with `developer: true` and `dev_reload` run only
  while the file `mods::DEVELOPER_TOOLS`, `mod-data/enshwick/developer-tools`,
  exists, on a dedicated server, a client and a game a client hosts alike:
  without it the mod is off before its `init`, with
  `mods::DEVELOPER_TOOL_OFF` in the log and on the Mods screen, and
  `dev_reload` stays off with a warning. The fake host has developer tools
  off by default and refuses a developer mod's `init` the same way; a
  developer mod's tests add `FakeHost::developer_tools(true)` (#893).
- **Breaking:** mod settings show only behind each mod's Settings button on
  the Mods screen: the player's own settings, then the world's. In a world
  the game runs, single player or hosted, those are that world's; in the
  main menu they are the settings new worlds start with, written to
  `mod-configs/<id>.toml`. Joined to another's server, the page opens the
  server's settings of the mod. The game's world settings show no mod rows
  any more. A dedicated server still keeps a world setting changed before
  its world loads in `mod-data/<id>/worlds/next.toml` for that world. Nothing
  changes for mod authors (#878). The screen that creates a world no
  longer offers mod settings; set them for new worlds in the main menu. In
  another's world the page shows the world settings the server sends,
  read-only, also on a server without Enshwick, and it follows a world that
  starts or stops while it is open. A world that loads takes a
  `next.toml` left from an older version once and logs it (#899).
- **Breaking:** the ABI version is a major and a minor, `abi::ABI_MAJOR`
  and `abi::ABI_MINOR`, starting at 5.0, instead of the layout hash
  `ABI_VERSION`. A field appended to a struct that starts with a `Header`, a
  function appended to `HostApi` or a new type is the next minor; any other
  layout change is a new major, and the layout tests fail without the bump
  the change needs. The loader loads a mod of its major built for its minor
  or an older one, and refuses another major or a newer minor with the
  versions and what to do, through `abi::check_abi` and its
  `CheckAbiError`. `Header` holds `abi_major` and `abi_minor` in place of
  `abi_version`, `enshwick_mod_abi` returns the major, `abi::OTHER_ABI` is
  gone, and the C header defines `ENSHWICK_ABI_MAJOR` and
  `ENSHWICK_ABI_MINOR`. Rebuild every mod once (#852).
- **Breaking:** `abi::Headed` has the constant `BORN`, the end of the fields
  every writer of the ABI major knows, which the loader requires of a mod's
  struct; `impl_headed!(T, born = N)` sets it once a minor appends to `T`.
  `abi::check_major` checks the value of `enshwick_mod_abi`, and
  `check_abi` takes the manifest header's `u16` major. `CheckAbiError`
  gains `BeforeMajors` for a DLL built before ABI majors, and its
  `OtherMajor` holds a `u16`. The ABI major moves only to the next one
  (#865).
- Item data on a leaving player's items waits for that character's next
  join and attaches again where the same item lies in the same slot,
  instead of going aside in the world's file; an item's stats apply again
  to the character that wears it (#782).
- **Breaking:** a mod does not build when a key of its texts lacks a text
  in a language of the new `Language::REQUIRED`, `en` and `uk`; add the
  missing Ukrainian texts (#838).
- **Breaking:** a mod's texts live in `src/texts.toml`, which
  `declare_mod!` embeds: `load.texts()` takes no argument and returns `Off`
  for a crate without the file, and `load.texts_from(toml)` hands over texts
  from a string, such as a data pack's. `enshwick::texts!()` writes
  `pub mod texts`, a constant per key such as `texts::SAFE_NAME` for
  `"safe.name"`, with `texts::value`, `texts::ALL` and `texts::TOML`. The
  build fails when a key has no `en` text, a table is no language code, or
  a translation fills in other values than its `en` text. Replace
  `load.texts(include_str!("texts.toml"))` with `load.texts()` (#827).
- **Breaking:** `Action::at` takes a closure that returns
  `Result<Subject, FindSubjectError>`; a `String` or `&str` reason turns into
  a `FindSubjectError` with `into`, so `Err(ask.say(..))` becomes
  `Err(ask.say(..).into())`. The hidden `packs::reload_loot` returns
  `loot::ReplaceDropsError` (#824).
- **Breaking:** `#[enshwick::config]` declares a settings struct: it derives
  serde's `Deserialize` and `Serialize` through the API's serde, refuses
  unknown keys and derives `Config`, so a mod needs no serde for its
  settings. `#[enshwick::config(default)]` adds serde's `default`;
  `validate` and `text` are the derive's struct attributes. `#[derive(Config)]`
  alone refuses a struct without `#[serde(deny_unknown_fields)]`. Replace
  `#[derive(serde::Deserialize, serde::Serialize, enshwick::Config)]` and
  `#[serde(deny_unknown_fields)]` with `#[enshwick::config]` (#795).
- **Breaking:** stat kinds and affixes take a content `Id`:
  `load.define_stat(id!("luck"), &def)`, `load.define_affix(id!("bear"), &def)`,
  and `load.open_stat(deps::lockers::id("luck")?)` for a dependency's kind.
  The `stats::builtin` kinds are `Id` constants. The text that names a kind
  or an affix is `<name>.name` in its owner's texts, and `stats::name_key`
  gives it: `StatDef::additive`, `multiplicative`, `flag` and `AffixDef::new`
  lose their text key, and `StatDef` loses `text`. `StatInfo` gains `text`, and
  `StatDef::from_data` is safe. Opening a kind of a loaded mod that does not
  export it returns `Off`, with the owner's exports in the log, and so does
  an id whose `<name>.name` is longer than a content id's name may be. The
  fake host refuses the same, the exports for a mod `FakeHost::exports`
  names (#797).

- **Breaking:** a mod's content is its own until its `exports` list the
  name, or the name it is a part of: `exports = ["locker"]` lets other mods
  name `locker` and `locker.recipe`. A required dependency's
  `deps::<alias>::id` is no longer `const` and returns `Result<Id, Off>`,
  `Off` for a name the dependency does not export; an optional one's returns
  `None` for it. `Load::add_pack` returns `Off` for another mod's content id
  a pack names outside that mod's exports. The loader logs the id with what
  the mod exports. `HostApi` gains `use_content`, which changes
  `ABI_VERSION`; rebuild every mod. The fake loader refuses the same for a
  mod `FakeHost::exports` names (#798).

- **Breaking:** `pack.toml` names its dependencies as
  `[package.metadata.enshwick]` does: `requires`, `after`, `recommends` and
  `breaks` are tables keyed by alias, each a mod id or `{ id, version }`, and
  `replaces` lists the mods the pack takes the place of. `PackManifest::requires`
  holds `PackDependency` values, and `PackManifest::dependencies` lists every
  table with its `Relation`. An alias is `[a-z][a-z0-9_]*`, unique across the
  tables, and neither `vanilla` nor a Luau keyword; `after` takes no version.
  Write `"you.lockers" = ">=0.1"` as
  `lockers = { id = "you.lockers", version = ">=0.1" }` (#784).

- A pack's files name a required mod's content by the alias `pack.toml`
  gives it, `lockers:locker` for `you.lockers:locker`, as `deps::lockers::id`
  does in a Rust mod; the alias of a mod the pack does not require is a
  problem at its line. A full content id still works (#785).

- A Luau mod's `enshwick.define_event` takes a local name, `greeted` for
  `<id>:greeted`, and `enshwick.deps` gives each mod of `requires`, `after`
  and `recommends` in `pack.toml` by its alias, with its `id` and
  `running()` (#788).

- **Breaking:** a mod's calls, points, services and events are its own until
  `exports` in `[package.metadata.enshwick]`, or in a pack's `pack.toml`,
  lists their local names. The loader refuses another mod everything else of
  a loaded mod: `Load::caller`, `extend_point`, `observe_point` and
  `on_mod_event` return `Off`, `service` returns `Off` and
  `optional_service` returns `None`, with the reason in the log. A point,
  event or call listed in `declare_mod!` and missing from `exports` fails the
  build. `Manifest` gains `exports` and `export_count`, which changes
  `ABI_VERSION`; rebuild every mod. The fake loader refuses the same for a
  mod `FakeHost::exports` names (#783).

- **Breaking:** `Load::caller`, `Load::extend_point` and `Load::observe_point`
  return `Off` when the mod requires the call's server or the point's owner
  and it does not serve or define it as declared; a required mod initialises
  first, so the loader knows at once and logs why. Before, the call answered
  `CallError::Unmatched` and the link stayed inert. The fake loader refuses
  the same: serve a required mod's call with `Installed::serve_call`, and
  define its point with the new `Installed::define_point`, before the mod
  starts (#777).

### Added

- Build tables for client 26320373 and dedicated server 26319703, the game
  update of 2026-11-02, so neither carries the previous table by patterns
  (#914).
- Build tables for client 26430625 and dedicated server 26430253, game
  version 1287369 of 2026-11-04 (#932).
- The Mods screen has an Interface demo button while developer tools are
  on in that game, so the demo opens without the console (#897).
- `World::set_muted` and `World::muted` mute a player in chat and lift the
  mute, on a dedicated server or in a game a client hosts. The server drops
  every line a muted player types before another player reads it and tells
  that player with a notice at most every 30 seconds; lines mods send pass.
  The loader keeps the mutes in `mod-data/enshwick/muted.txt` and never
  mutes an administrator online or the host. `HostApi` gains
  `chat_mute_set` and `chat_mute_has` as ABI 5.1; the fake keeps the list
  (`Installed::muted`) (#881).
- `enshwick::deps!()` makes `src/deps/<alias>.rs`, which
  `cargo enshwick deps` writes, the public module `deps::<alias>` when the
  file exists (#803).
- The built-in stat kinds have names in the loader's texts, in every
  language the game offers: the `<kind>.name` key of each kind's
  `StatInfo::text`, such as "Max Health" for `health_max.name` (#831).
  The names are the game's own texts in each language, so lightning reads
  "Shock" as the game's tooltips do (#851).
- `Relock`, `RelockRw` and `RelockWait` take a `Mutex`, an `RwLock` and a
  `Condvar` wait under the API's poison policy: the state a panicking thread
  left is kept, the poison cleared and the place logged, so a mod needs no
  lock helper of its own (#821).
- `FakeHost::items`, `recipes`, `workshops`, `crafting_menu` and `ui_images`
  set every engine fact one area's layouts resolve, and `FakeHost` answers
  `EngineFacts`, so a test lays out its game data by `ItemLayout` and the
  other layouts rather than by offsets of its own. `ImageLayout::resolve`
  takes any `EngineFacts`, as the other layouts do (#806).

- `FakeHost::world` sets the current transform and used item types `World`
  needs and where a transform keeps its position, orientation and scale;
  `FakeHost::inventory` sets what `Inventories` reads slots, durability and
  meters by. `test::facts` names each fact a test lays its blobs out by, and
  `FakeHost::without_fact` drops one, so a world or inventory test copies no
  type hash or offset of its own (#809).

- `FakeHost::game_events` sets the hit, death and equipment change events,
  the hit history and experience credit a death reads its killer from, and
  damage bits, an attack category and an equipment slot numbered unlike the
  API's; `FakeHost::map_waypoints` sets each player's waypoint;
  `FakeHost::effect_events` sets the NPC command, threat and ping events
  `Effects` raises; `FakeHost::loot` sets the components loot from destroyed
  things checks. `test::facts` names their facts, and the loot slot's, so a
  test of these areas lays out and reads its events by them (#871).

- `FakeHost::vanilla_items` lists items in the game's item registry by
  their debug names, so a mod's test finds them with
  `content::vanilla::item` as in the game (#880).

- `FakeHost::meters` sets what `MeterLayout` resolves, and
  `FakeHost::container_kinds` the markers `ContainerKinds` tells holders
  apart by, which `test::facts` names, so a mod's test of item meters or
  containers copies no type hash or offset of its own (#877).

- `content::vanilla::item`, `recipe`, `loot_table`, `station` and `workshop`
  name the running game's content by its debug names, so a mod's code holds
  no vanilla GUID; `deps!` offers them as `deps::vanilla`, and no dependency
  takes the alias `vanilla` (#780).

- `deps!()` writes a module `deps` with a module per alias of `requires`,
  `after` and `recommends`: `deps::lockers::ID` and `deps::lockers::id("locker")`,
  the dependency's content id, a constant for a required dependency and an
  `Option` for an optional one, `None` while it does not run. `#[call]`,
  `#[point]`, `#[service]` and `#[event]` take a local name, the mod's own,
  or one of a dependency with `of = <alias>`. `Id::of` and `Id::try_of` build
  an id from its two sides in a constant, and `mods::is_running` says whether
  a mod runs (#773).

- `content::id!("locker")` names the mod's own content by its local name:
  a constant `Id` whose mod side, `<mod>:`, comes from the
  `[package.metadata.enshwick]` table at build time, so its GUID stays a
  constant. `Id::part("name")` and `Id::try_part` derive the id
  `<mod>:locker.name` from it, in a constant too (#766).

- `Ui::map_marker_types` lists the client's map marker types from the
  game's registry, each a `MapMarkerType` with its key, its
  `MarkerTypeSorting` group and the game's flags, and `Marker::marker_type`
  shows a mod's marker with one of them (`HostApi::map_marker_types`,
  `MapMarkerTypeInfo`; `UiMarker` takes the type in place of its reserved
  field); the fake host serves a registry with
  `FakeHost::map_marker_types` (#728).

- `developer: true` in `manifest!` (`ManifestFlags::DEVELOPER`) marks a mod
  as a developer tool. While one runs, or the file
  `mod-data/enshwick/developer-tools` exists, every player reads an
  upper-case warning in chat at join, on the Mods screen and in the main
  menu's line. The loader setting `motd` is a message of the day players
  read in chat at join (#726).

- `Load::apply_config` reads the settings, hands them to a closure at once
  and after every change, and returns them (#721).

- A part of the loader that a panic turns off, such as the HUD items, a
  window or map markers, shows on the Mods screen and in the status summary
  with its reason; each window and menu entry turns off alone. A player who
  joins a server gets one chat line naming what is off there (#683).

- A panic in a mod logs a line at `error` with its message, place and
  thread, and the reason of a mod a panic turns off carries the panic's
  message; a panicking `init` turns the mod off with that reason (#682).

- A world whose save moved to another folder keeps its mods' data: the
  loader moves the folders of the world it came from to its new key, or
  copies them while the old save is still there (#677).

- A world store whose file does not read shows on the Mods screen as the
  feature `world store <name>` off, with the reason (#675).

- `WorldStore::shut_reason` says why the running world's file did not read
  while the store stays shut, and the loader's status summary shows it
  under the mod (#668).

- `PackManifest::enshwick`: a pack's `pack.toml` may name the Enshwick
  releases it is made for, such as `enshwick = "=1.0.0-alpha.12"`; a loader
  of another release skips the pack and logs both versions (#661).

- `files`: `read_if_present` and `read_to_string_if_present` tell a
  missing file from one that does not read, and `write_atomically` writes a
  file whole, flushed to disk, keeping the old one as `backup_path`.
  `Store`, `WorldStore` and `Hold` write through it, so a store keeps
  `<name>.toml.bak` beside its file (#658).

### Changed

- **Breaking:** `NewWorkshop` takes one `id`, the station item, and derives
  the rest from it: the template `<id>.template`, the workshop
  `<id>.workshop`, the recipe `<id>.recipe` and the tags `<id>.name` and
  `<id>.description`, each also a method. `named` and `described` choose
  whether the station takes its own name and description, `recipe_cost`
  adds the station's recipe, and `NewWorkshop::new(id, like)` fills the
  rest. `StationRecipe` and the fields `item`, `template`, `workshop`,
  `name`, `description` and `station_recipe` are gone. A data pack's
  workshop names its texts by the same tags (#768).

- **Breaking:** `Id::name` is gone: an `Id` writes its full id through
  `Display`, and two ids are equal when their GUIDs are. `Id::new` takes
  an id in full, for tests and tools, as do `BuffTypeId::named` and the
  other `named` game ids; a mod's own buff type is
  `BuffTypeId::from_guid(id!("warmth").guid())` (#766).

- **Breaking:** a mod names itself once, in the `[package.metadata.enshwick]`
  table of its `Cargo.toml`: `id`, `name`, `side`, `join`, `reload`,
  `developer`, `replaces`, the `builds` rows and its dependencies under
  aliases (`requires`, `after`, `recommends`, `breaks`, each a mod id or
  `{ id, version }`). `declare_mod!(Type)` reads the table when the mod
  compiles, takes the version, description, authors, licence and homepage
  from `[package]`, and lists points, events and calls after the type
  (`declare_mod!(Type, points: [..])`). `manifest!` and `Mod::manifest` are
  gone; a key, side, id or alias the table does not take fails the build
  with its name. `test::declare_mod!(Type, "<toml>")` gives a test mod its
  table inline, so one test binary declares several mods (#759).

- `stats::Origin::Mod` names its mod by the new `mods::ModIndex`, its place
  in load order, which `ModIndex::entry` and `ModEntry::index` resolve
  (#719).

- The fake host refuses the hooks, mid-function hooks, code patches,
  points and rates the loader refuses, with the loader's status: a mod's
  test now fails where the game would. Both take the rules from one place.

- The ABI layout file lists each field's type, and a function pointer's
  signature, so a changed signature is another `ABI_VERSION`. Every mod
  needs a rebuild (#681).

- `Stats::set_item`, `Affixes::roll`, `Load::add_loot_affixes`,
  `Load::add_craft_affixes`, `AffixLoot` and `AffixCraft` need the
  `unstable` feature: they keep their values as item data, which sets aside
  a value on an item no load finds after a restart (#673).

- `item_data` and `entity_data` need the `unstable` feature: after a
  restart, a value on an item no load finds stays aside. `ItemInstance` moved
  to `inventory`, and `stats::SetError` names the error of
  `Stats::set_item` (#665).

- `abi::ABI_VERSION`, a hash of the committed ABI layout, replaces
  `ABI_MAJOR` and `ABI_MINOR`; `Header` carries it as `abi_version`, and the
  C header defines `ENSHWICK_ABI_VERSION`. The loader, a mod's host check and
  `cargo enshwick` load only mods built for exactly this version and name the
  release to rebuild any other for (`abi::OTHER_ABI`). `cargo enshwick new`
  pins `enshwick` with `=`. Every mod needs a rebuild (#657).

### Fixed

- A damage filter sees shroud damage on the dedicated server build
  26319703: the loader hooks the shroud site one instruction earlier, where
  no branch of its function lands inside the hook (#922).
- Hosting a world no longer crashes about 5 seconds after the character
  loads: the own channel asks the session for its packet size before it
  makes a socket, and a session whose packets hold no message keeps the
  channel off with one warning, without a socket or a retry every 5 seconds,
  until the game ends (#932).
- A crash in game code the loader called, with no mod's code on the stack,
  reads `in the game, called from enshwick` with the frame and its offset
  in the loader, not that Enshwick was not involved (#932).
- Game code changed while a mod loaded, ran `init` or ran `ready` is put
  down to that mod only when the change jumps into its DLL, directly or
  through up to three more jumps, also for a DLL skipped as no mod of this
  ABI; any other change reads `by another program`, without the mod's
  stage, since another program's thread may write at any time (#932).
- A changed client no longer passes the chat mute or forges an emote or
  notice line by sending a chat type other than typed text: the server tells
  a player's line by where the game posts it and posts it as typed text,
  with a log line naming the account (#919).
- A dedicated server where no mod subscribes to `WorldLoaded`,
  `ShutdownStarted` or data that needs them now loads each world's settings
  and record and raises `WorldLoaded` again (#916).
- Hooks that read the caller frame are armed on a client whose own start
  uses most TLS slots: the loader takes its slots first, and gives back the
  ones it took when it cannot have all of them (#914).
- A mid-function hook is refused when the loader cannot move its first bytes
  cleanly: a branch of its own function lands inside them, or the encoder
  would split one of them into several. Relays and trampolines now carry
  unwind data, so a stack walk or exception passes a frame stopped in one; a
  function whose unwind data cannot be read is still hooked, without it, and
  the loader logs why (#872, #873).
- An item data value cleared off the game thread, or while its slot did not
  read, stays cleared: the value a joining player's item still waited for
  in the world's file no longer comes back at the next look (#911).
- A mod whose binary holds declarations that do not read, such as a
  dependency's built with another enshwick, or damaged ones, gives the
  loader its manifest without schemas or exports and stays off with the
  reason: the log, the status report and the Mods screen name the mod and
  say, in the loader's texts, to update Enshwick for a newer format or to
  rebuild the mod for an older one or damaged declarations. Before, the loader got no manifest and
  could not name the mod. `ReadSectionError::Format` no longer gives advice
  in its message (#906).
- Dev reload counts every call a mod makes since it loaded, by its own
  handle: a mod that registers actions, channels, filters or other state
  in `ready` or a callback is refused a reload with those calls named,
  instead of leaving them with the old copy. Queries and one-shot changes
  never stop a reload (#886).

- `files::write_atomically` tries the backup and the rename again for
  about 50 ms while another program or writer briefly holds the file, and
  writers of one file at the same time no longer refuse each other's
  writes (#900).
- A code patch that a thread stands in, or would return into, through every
  wait at arming is not written under it: the patch waits, and its mod
  waits with it, its hooks and mid-function hooks passed by while the rest
  of it runs; the Mods screen, the status report and the log show it
  waiting. The patch is tried again after the first step of the running
  world, or the first interface frame on a client that does not host, then
  up to three more times a minute apart; a thread that cannot be checked
  counts as one inside. When it goes in, the hooks come on; after the last
  try the log names the patch with "a thread stayed inside it through every
  wait" and the mod is turned off. A loader patch does not wait: it is
  skipped and turns off only the feature it serves (#860, #903).
- A poisoned lock's warning names the line that took the lock, not a line
  inside the API (#821).
- The command file runs no line again when it does not read for a while,
  as when another program holds it open, and logs that at most once a
  minute and again when it reads. A file that is deleted and made again, or
  replaced by another file, runs from its start when it holds none of the
  lines that ran, and counts as an edit otherwise. A file that does not read
  at start skips only the lines it held then, and says how many (#861).
- A bad value in `mod-configs/enshwick.toml` holds closed only the
  protections it could stand for: its own key, or every missing one when the
  bad key is unknown or a table. A file that is not TOML names the line and
  column where it stops reading, and the log says the defaults apply
  instead of the rest of the file (#856).
- A `mods.toml` that does not read or parse, such as one saved in another
  encoding or held open by another program, is never written over with
  every mod on, and the mods off in its backup `mods.toml.bak` stay off. An
  `enshwick.lock` that does not read is left as it is. The loader writes
  `mods.toml`, `enshwick.lock`, `enshwick.toml`, a mod's default settings
  and the recipe template atomically, keeping the old file as `.bak` (#863).
- `Load::world_store` refuses the names `settings` and `save`, whose files
  the loader keeps in the same world folder, so a store no longer writes
  over the world's settings (#680).
- The loader and its stub load mods, native DLLs, chained proxies and the
  loader itself so that their imports resolve only from the DLL's own
  folder, the game's folder and the system folder, never from the current
  directory or `PATH`; a mod ships every DLL it imports beside itself. The
  crash report hooks the system's `dbghelp.dll`, never a proxy of that name
  (#869).

- Migrations run once per world, all or nothing: each world keeps its own
  record, `.migrations.toml`, and a copy of the files each migration
  changed under `.backup/`, put back when a write fails or the game stops
  part way. A record or store that does not read turns the mod off with
  the reason instead of being skipped or read as empty (#670).
- The loader's log files roll over during a run as they do at start, once
  `all.log` would pass 32 MiB or `loader.log` or a mod's file 8 MiB, so
  a server that runs for weeks no longer fills its disk with logs; the new
  file's first line says where the earlier lines went (#876).

- `Store` and `WorldStore` fill every key a file lacks from `T::default()`,
  so a store whose type gained a field still reads (#672).

- `WorldStore` writes a value again at the next save when its background
  write failed, instead of dropping the change (#667).

### Removed

- **Breaking:** the shared actions window is gone: the F7 key, its line on
  the HUD, the Actions button above the Mods screen's list, `Action::hint`,
  `sheet::Entry::hint` and `ActionCall::HINTS`. A mod's actions show under
  its name on the Mods screen, and its own controls and screen panels run
  them with `Actions::run` (#933).
- **Breaking:** dev reload is gone: the loader setting `dev_reload`, the
  copies under `mods/enshwick/reload/`, `ManifestFlags::RELOAD`, the
  `reload` key of a mod's table, `Mod::shutdown` and the
  `enshwick_mod_shutdown` export with `abi::exports::SHUTDOWN`. A changed
  mod takes a restart. The manifest `enshwick_mod_query` returns stays
  valid for the process. Delete `reload = true` and `shutdown`; an old
  `mods/enshwick/reload/` folder may be deleted by hand (#912).
- **Breaking:** the loader no longer watches data packs' files: a changed
  `loot.toml`, changes of values and Luau scripts take the next start, on a
  dedicated server as on a client. `Pack::same_content`,
  `Pack::same_beside_changes` and `enshwick-luau`'s `Runtime::reload`,
  `Runtime::runs` and `ReloadError` are gone (#912).
- **Breaking:** the console's `enshwick reload <mod id>` is gone; a mod
  reads a changed settings file as before, through its settings change
  event (#912).
- **Breaking:** the migration machinery is gone: `Load::migrate`,
  `migrations::Migration`, `Migrations`, `MigrationError`,
  `abi::MigrationStep`, `abi::Migration`, `abi::MigrationSet`,
  `abi::MigrateFn`, `HostApi::migrate`, the fake host's `migrate_settings`,
  `migrate_store`, `migrations` and `FakeHost::other_settings`, and the
  loader setting `migrations_dry_run`. The loader no longer rewrites a mod's
  settings or world stores for a new version and keeps no record: a mod that
  changes a format reads the old one itself. Delete `migrations_dry_run` from
  `mod-configs/enshwick.toml`; `mod-data/enshwick/migrations.toml` and each
  world's `.migrations.toml`, `.backup/` and `.under-way.toml` are no longer
  read and may be deleted by hand (#912).
- **Breaking:** content renames stand alone: `Load::rename_content` takes a
  `content::renames::Renames`, built with `Renames::new().rename(old, new)`,
  in place of `rename_content` steps, and `content::renames::current_id`
  replaces `migrations::current_id`. `HostApi::rename_content` takes an
  array of `abi::ContentRename` in the place of `HostApi::migrate`, so the
  ABI is 7.0: rebuild every mod (#912).
- The loader no longer saves the build table it carries to a game build
  without its own: it searches the patterns on every start. A
  `mod-data/enshwick/carried-<side>.txt` and its `.bak` left by an earlier
  build are no longer read and may be deleted by hand (#912).
- **Breaking:** `was: [...]` in `manifest!` and `Relation::WAS` are gone. A
  mod keeps one id: the loader no longer copies a former id's settings and
  data, no longer finds a mod, its requirements, points, calls, events,
  content or stats by a former id, and `migrations.toml` no longer keeps a
  `[carried]` table. `replaces: [...]` still takes ids of the old form,
  which `abi::is_valid_former_id`, now `abi::is_valid_old_form_id`,
  accepts (#756).

## [1.0.0-alpha.11] - 2026-10-28

### Added

- The `unstable` feature also holds what rests on engine facts not yet
  seen in the running game: the game rates (`rates`), changes of
  `Field::MaxStackSize` and `Field::Slots` from a mod (refused with `Off`
  without the feature), the damage filters, `events::PlayerDied`, the
  `killer` fields of `EntityDiedEvent`, and `Load::add_recipe`,
  `add_recipe_with` and `derive_recipes` (#649).

- `Load::request_base_limits` takes up to 179 bases: the loader grows the
  game's bases objects and keeps bases past 16 behind its array, on both
  sides, and `BaseLimit::max_bases` reads 179, or 16 on a build where the
  loader cannot arm every site it needs. A server holds the bases its mods
  asked for; a joined client with bases past 16 armed groups every base the
  server does, and one without groups 16. `FakeHost::without_base_limit`
  plays a build without the base code, `FakeHost::without_bases_past_16` a
  build that raises the zones but keeps 16 bases, and
  `Installed::requested_base_limits` tells the largest request; it replaces
  `base_limit_raised`. The docs of `altars::grouping` and
  `altars::base_limit` name both requests (#647).

- The `unstable` feature holds what may still change in any release, so
  1.0 promises only the rest: `world`, `map` with `Load::fog_of_war` and
  the map markers of `ui`, `actions`, `console`, the script binding
  (`script`, `#[derive(Script)]`, `#[script]`), calls (`#[call]`,
  `Load::serve_call`, `Load::caller`, `services::Call` and its kin) with
  the described calls, events and points of script runtimes,
  `Effects::teleport` and `Effects::ping`, the knowledge revokes and
  `Load::on_knowledge_input`, `Load::request_base_limits`, and the world
  edit variants of `WorldError`. Each item says so in its docs, the Luau
  definitions mark `world` and `caller`, and the book's Stability chapter
  names what is stable and how the ABI versions from 1.0 (#643).

- `Load::request_base_limits`, behind the new `unstable` feature, asks for
  up to 255 altars a Flame level (ABI 4.1,
  `HostApi::request_base_limits`), and `BaseLimit` tells the game's own
  bases and the most a mod may ask for, with `BaseLimit::past_vanilla`
  (#641).

- `abi::DAMAGE_TYPES` (`ENSHWICK_DAMAGE_TYPES` in C), the length of a hit's
  damage amounts, and `DamageTypeNew::index`, a type's place in them; the
  loader's damage and stats code count by them too (#637).

- `voxels::PER_METRE`, the voxels a metre on every axis, which the
  loader's terrain edits now read too (#632).

- `RecipeKind::ComfortFurniture` (`comfort-furniture` in a data pack, ABI
  code `RecipeKind::COMFORT_FURNITURE`) for placed props that carry the
  item tag of the game's Comfort Furniture crafting group; a prop with the
  Decorative tag too stays `Decorative` (#628).

### Changed

- Breaking: names the game has take its own. `DamageCause::Impact`,
  `FallDamage` and `Suffocated` (`DamageCheck::IMPACT`, `FALL_DAMAGE`,
  `SUFFOCATED`) replace `Hit`, `Fall` and `Drowning`;
  `Rate::FactoryProductionSpeed` and `ResourceDropStackAmount`
  (`RateId::FACTORY_PRODUCTION_SPEED`, `RESOURCE_DROP_STACK_AMOUNT`) replace
  `WorkshopSpeed` and `ResourceDrops`; `ExperienceGroup::ExplorationQuests`
  (`RateId::EXPERIENCE_EXPLORATION_QUESTS`) replaces `Exploration`;
  `Teleport::search_best_spawn_position` replaces `best_spawn`, and
  `Spawn::orientation` with `orientation_yaw` replaces `facing` and
  `facing_yaw`. Names that are enshwick's own say so in their docs (#648).
- Breaking: `abi::TickData::elapsed_steps()` is gone; read the field of
  the same name. Its accessors no longer guess for loaders of an older
  minor, which the ABI never pairs with a mod, and the ABI docs and the C
  header drop their per-minor history notes (#645).
- Breaking: `SkillNode` is `abi::SkillNode` alone; `world` no longer
  re-exports it (#643).
- Breaking: `WorldError` is `enshwick::WorldError`, shared by every module
  that acts on the server's world, and `ComponentType` is
  `ecs::ComponentType`, resolved with `ComponentType::resolve` in place of
  `World::component_type`; `WritableType::resolve` replaces
  `World::writable_type`. `ecs::Components::component` takes a
  `ComponentType` in place of its hash. Inventories, loot and the kill
  credit of `EntityDiedEvent` no longer need the world's reads (#642).
- Breaking: ABI 4.0. Filter inputs and the death record take the game's
  names. `Load::on_craft` hands the game's `CraftRecipeEvent` (`CraftRequest`
  is gone) and `CraftCheck` names its fields `crafting_operator_id`,
  `crafting_station_id`, `recipe_id` and a `u16` `recipe_amount`.
  `PlayerDeathData` has `cause_guid`, `was_deadly_fog` and the causes
  `IMPACT`, `FALL_DAMAGE` and `FOG`. `DamageCause::Fog` and `DeadlyFog`
  (`DamageCheck::FOG`, `DEADLY_FOG`) replace `Shroud` and `ShroudDeath`.
  `BedCheck` names `npc_id` and `bed_id`. The zone check is
  `Load::on_building_zone_check` with `BuildingZoneCheck`
  (`HostApi::building_zone_check_filter`), and the fake host's
  `building_zone_check` (#635).
- A mod whose `init` returns `Err(Off)` hands the loader its reason: the
  Mods screen shows it under the mod and the log names it, an `Off::text`
  in the reader's language (#634).
- Breaking: `Entity` has no serde form, since each load of a world numbers
  its entities anew; `Prop` has none either, and a `Capture` keeps
  `CapturedProp`, the item and transform without the entity. Entity data
  refuses an entity no load finds again, a player's character, with
  `SetError::NotKept` (`Status::NOT_KEPT`, ABI 3.5) (#631).
- Entity and item data keep each value under its entity's place, the
  template and position as the save keeps them or the container and slot,
  and find it again after a load; a value no place names for certain goes
  aside in the world's file and never attaches again (#631).

### Fixed

- With the base limit raised, every altar zone the game lists joins its
  base: the game copied only the first 16 into its bases, so zones past
  16 had no comfort, crafting from chests or survivors (#641).
- "Remove water" on a Flame Altar clears every zone of its base, not only
  the first 16 (#641).
- After a restart that followed any added or removed entity, an entity or
  item data value could land on another entity of the same template; values
  now follow their entity's place. Values of a file written before this
  stay aside, attached to nothing (#631).
- Item data on a leaving player's items goes aside in the world's file
  instead of being dropped with the items the game removes, and a place
  keys exactly as the save keeps it, a negative axis included (#640).

## [1.0.0-alpha.10] - 2026-10-28

### Added

- `Off::text(key, args)` turns a feature off with a text of the mod's
  texts: the Mods screen, the status summary and the log show it in the
  reader's language. A `ConfigError::text` turned into an `Off` stays a
  text (#630).
- `Hold::set_text(reason, key, args)` sets a hold whose reason the log
  shows in the reader's language while the mod's texts are loaded, and as
  `reason` when they are not; a hold file of one line reads as before
  (#630).
- `BuffTypeId` and `NpcId`, the game's id of a survivor or other NPC, are
  ABI ids with a `Shape` (ABI 3.4); they print as their number, points and
  events carry them, and a Luau script reads and answers them as
  `buff_type_id` and `npc_id`. Every id the game derives from a GUID has
  `named` (#623).
- `loot::LootContainerId`, the game's name for a loot roll's node and
  labels (#623).
- `RecipeKind::Decorative` (`decorative` in a data pack, ABI code
  `RecipeKind::DECORATIVE`) for placed props that carry the item tag of
  the game's Decorative crafting group, so `Recipes::Kind`,
  `Rate::RecipeOutput` and `RecipeView::kind` pick decorations by the
  game's own grouping (#616).
- The title screen shows the loader's line under the game's version,
  `Enshwick 1.0.0-alpha.9 · mods: 6`, with the mods off and a warning when
  the game version leaves features off (#624).
- `Language::OFFERED`, the languages the game's settings offer, and
  `Texts::missing_in(languages)`, each language's missing texts, so a mod's
  test holds its texts complete for every offered language (#618).
- Every id type prints as its number (`Display`): `Entity`, `ItemId`,
  `PlayerKey`, `RecipeId`, `AffixId`, `SkillNode` and `KnowledgeId` go
  into a log line as they are (#615).
- `KnowledgeId` names a knowledge value: a recipe's, a quest's or any
  other the world or a player keeps; a `RecipeId` converts into it
  (ABI 3.2) (#615).
- `ItemId::from_guid`, `RecipeId::from_guid` and `KnowledgeId::from_guid`
  give the game's id of a GUID with its type, in a constant too (#615).
- `KnowledgeId` and `SkillNode` have a `Shape`, so services, events and
  points carry them; a Luau script changes an answer of any id type
  (#619).
- `Load::on_tick` runs a tick handler on a period of wall time and returns
  a `TickPeriod`, whose `set_every` changes the period while the game runs;
  `Load::on_every_step` runs one on every server step. A step a handler
  skips never enters the mod (`HostApi::subscribe_tick`,
  `HostApi::set_tick_every`, `TickHandle`, ABI 3.3) (#614).
- `TickData` carries the steps and the time since the handler's last call,
  the average step interval and, with timed diagnostics, the mod's recent
  cost per handler call: `elapsed_steps`, `elapsed`, `step_interval` and
  `cost`, with `TickData::new` and `with_elapsed` for tests (ABI 3.3) (#614).
- The fake host runs steps as the loader does with `Installed::tick` (#614).
- `Map::frame` returns a `MapFrame`: where the scene's map starts, how far
  it reaches and the size of its cells, in metres, read from the game's
  data once per scene like the markers (ABI 3.4, `HostApi::map_frame` and
  `MapFrameInfo`); the fake host serves one with `FakeHost::map_frame`
  (#627).

### Changed

- Breaking: `survivors::SurvivorId` is `NpcId`; the buff and survivor ABI
  structs, `HostApi::remove_buff`, `summon_item` and the survivor status
  merge take `BuffTypeId` and `NpcId`, and `BuffTypeId::from_guid` takes a
  `Guid`. The fake host's `summon_items` and `survivor_status` carry the
  ids (#623).
- Breaking: `Roll::node` and `Roll::labels` are `Option<LootContainerId>`,
  `None` where the game has none, and `Source::nodes`, `labels`,
  `with_nodes` and `with_labels` take `LootContainerId` (#623).

- Breaking: `Load::on::<Ticked>` runs the handler every
  `Ticked::DEFAULT_EVERY` (100 ms) instead of on every step; so do Luau's
  `enshwick.on("Ticked", ...)` and the scheduler, whose `next_tick` runs on
  its next pass, within that period. `Load::on_every_step` keeps the old
  timing (#614).
- Breaking: `StepClock::step(instant)` is `StepClock::advance(elapsed,
  steps)`, and the mod's step clock moves by the time its ticks carry,
  without reading the clock itself (#614).
- The loader reads the clock once per server step and hands that reading
  to every part of the step that needs the time (#614).
- `abi::read_headed` copies a struct in one move when the writer's struct
  covers all of it, so a larger event struct costs a handler no more (#614).
- Breaking: `MapSnapshot` carries the map's `frame`, and
  `MAP_SNAPSHOT_FORMAT` is 2 (#627).
- Breaking: `Guid::id` is `Guid::fnv1a`, the bare hash, and `Id::id` is
  gone; `ItemId::from_guid(id.guid())` and its siblings take their place.
  `World::used_item` returns an `ItemId`, and `migrations::current_id`
  takes and returns one (#615).
- Breaking: the knowledge calls, `KnowledgeChanged`, `QuestCompleted` and
  their ABI structs take `KnowledgeId`; `Knowledge::quests` returns them.
  `SkillNode` is an ABI type, and `abi::SkillCheck::node` and
  `HostApi::skill_override` take it (#615).
- Breaking: the fake host's `survivor_lookup` takes a `SurvivorId` and
  `Option<Entity>` for no entity and returns the mod's `Answer`;
  `set_knowledge`, `grants`, `revokes` and `account_changes` carry
  `KnowledgeId`, and `None` for the world (#615).
- A text missing in a regional language comes from its main variety before
  English: `pt-br` from `pt`, `es-mx` from `es-419` and `es`, `fr-ca` from
  `fr`, `nb` from `no` (`Language::lookup_order`) (#618).
- The loader's own texts sit in a file per language, and every console
  answer, the status summary, the per-mod costs, the conflict report and
  the interface demo follow the reader's language (#618).
- A player's game tells the server its language when it joins; the
  loader's answers, join notes and mod names to that player follow it, and
  on a server `i18n::language()` is that player's language while the loader
  asks a mod about the player. The loader's setting `language` sets the
  language of its console. The join message protocol moved to version 2
  (#620).
- `ConfigError::text(key, args)` refuses settings with a text of the mod's
  texts, which each player reads in their own language; the `validate` of
  the `Config` derive takes any error that converts into `ConfigError`
  (`String`, `&str` or a `ConfigError`) (#620).
- The Mods screen scrolls its lists in the game's own scroll area instead
  of paging them, and a text setting takes typed text in the game's own
  text field, set on Enter. A game build without either keeps the pages
  and the read-only line, and the log names what is missing (#625).

### Removed

- Breaking: `Load::modify_recipes`, `RecipeEdit` and `modify_recipes_in`;
  a data change through `Load::change_recipes` or a `Rate::RecipeOutput`
  changes recipe counts by kind (#616).

### Fixed

- The Mods screen shows a secret setting as "(secret)" and never its value
  (#626).

## [1.0.0-alpha.9] - 2026-10-27

### Added

- `code::find_each_unique` finds many patterns in one pass over the code,
  each with the result `Pattern::find_unique` gives (#598).
- `World::account_action` asks the game to kick, ban or unban an account
  (`AccountAction`); a ban of an account that is not online goes straight
  onto the server's ban list (`HostApi::account_action`,
  `AccountActionType`). The fake keeps a ban list
  (`Installed::banned`, `removed`) (#586).
- With `allowlist = true` in the loader's settings, a dedicated server lets
  in only the accounts `mod-data/enshwick/allowlist.txt` lists, and its
  administrators; the console's `enshwick allowlist add|remove` and
  `World::set_allowlisted` change the list, `World::allowlisted` reads it
  (`HostApi::allowlist_set`, `HostApi::allowlist_has`, ABI 3.1). The
  fake keeps the list (`Installed::allowlisted`) (#602).
- `error_once!` and `info_every!`, so every level that has a once or a
  periodic macro has both (#597).

### Changed

- `World::account_action` refuses a kick or a ban of a hosted game's host,
  succeeds for a ban of an account on the ban list already, and refuses a
  ban the game's list does not take instead of answering that the action
  is missing; the console says so in its own words. The fake takes the
  host with `FakeHost::host_key` (#606).
- The crate docs say to depend on the crate from crates.io and carry a
  module map, the feature table and the target; docs.rs builds every
  feature. The Luau definitions describe events, codes and permission bits
  in plain words, without Rust paths (#604).
- Breaking: the ABI is 3.0. A mod built for ABI 2 is refused and needs a
  rebuild against this release; the C header's `ENSHWICK_ABI_MAJOR` is 3 (#599).
- Breaking: ids have their own types across the ABI and the safe API.
  `Entity`, `ItemId`, `PlayerKey` and `RecipeId` live in the ABI module,
  re-exported from the crate root, and the C header declares them as
  `EnshwickEntity`, `EnshwickItemId`, `EnshwickPlayerKey` and
  `EnshwickRecipeId`; `ecs::Entity` is now `enshwick::Entity`. Account keys
  (`Player::key`, `Peer::Player`, actions' player lists,
  `Knowledge::grant_account`, `World::account_action` and the allowlist),
  item ids (inventory ops and slots, drops, interactions, vetoes, summons,
  `ItemInstance`, terrain materials) and recipe ids (`CraftRequest`,
  `CraftRecipeEvent`) take them, and the fake host's methods do too.
  `affixes::AffixId` names an affix in this process (`Load::define_affix`,
  `Affixes::info`, `Line::affix`), and `world::SkillNode` a skill node
  (`Skill::node`). `Summon::ammo` is an `Option`. Point and event schemas
  name the four ABI ids as built-in types, so `cargo enshwick point` writes
  them as the API's types (#608).
- Breaking: `Load::on` subscribes to typed game events too, as Luau's
  `enshwick.on` does: `load.on::<EntityDiedEvent>(..)` replaces
  `load.on_game`. `events::Kind` is the one trait `on` takes; the loader
  events' `EVENT` constant and raw read moved to `events::LoaderEvent`,
  which `FakeHost::raise` takes. `game_events::Kind` is gone (#597).
- Breaking: `Load::event_type` and `Load::event_types` are
  `game_event_type` and `game_event_types`, the names Luau uses;
  `FakeHost::event_type` is `game_event_type` (#597).
- Breaking: `Load::on_skill` takes the `Skill` and finds its node itself;
  `Load::skill_node` and `SkillCheck::node` are gone, and `SkillCheck` is
  `#[non_exhaustive]` (#597).
- Breaking: `Load::buff_modifiers` is `add_buff_modifiers` (#597).
- Breaking: `mods::all()` lists the loaded mods; the crate root's
  `enshwick::mods()` and `Host::{mods, join_missing, replaced}` are gone,
  so each list has one call: `mods::all`, `mods::join_missing`,
  `mods::replaced`. `mods::label` is hidden: `ModEntry::label` names a mod (#597).
- Breaking: `ReadPackError::TooLarge` names the `limit` the file broke, and
  `PackFiles::read_dir` refuses a pack with more than `MAX_ICONS` icons
  (`ReadPackError::TooManyIcons`) or an icon over `MAX_ICON_FILE`; icon
  PNGs past `icons::MAX_SIDE` pixels do not decode (#596).
- `mods::join_missing` leaves out an entry with new text once the loader
  keeps 64 KiB of text servers advertised (#596).
- `declare_mod!` exports the five functions under their C names only
  outside test builds, so one test binary can declare several mods (#591).

### Fixed

- A server rates the settings queries, setting changes and actions queries
  of a player who is no administrator, 2 a second in bursts of 8 (#596).
- Settings errors name the key and the expected type, and the line where
  the text is at hand, never the value: the settings check's reason, the
  settings read at start, table settings, join values, migrations, and
  `ConfigError` and `MigrationError` made from a TOML error. The warning for
  a value held to its range no longer shows the old value (#594, #595).
- `Schema::parse` refuses a field or group key with an empty part, such as
  `auth..token`, and `Load::table_config` a field with an empty key; the
  loader refuses such a schema, and the mod's warning names the key (#593).

### Removed

- Breaking: the retired `HostApi` entries `retired_command`,
  `altar_zones_control`, `set_altar_zones` and `altar_limit`, with
  `AltarZoneSize` and `AltarLimitFn`; every later entry moves up. The ABI
  docs no longer say in which minor of ABI 2 a field came (#599).
- Breaking: `Load::settings`, which read the settings file into any
  `Deserialize` type past the stages, `sync` and `secret` checks: derive
  `Config` and call `Load::config` (#597).

## [1.0.0-alpha.8] - 2026-10-27

### Added

- `packs::script_files` lists the scripts `PackFiles::read_dir` would read,
  without reading them. The loader lists a Luau mod's scripts each time it
  looks, so a script added, removed or renamed while the game runs reloads
  the mod with `dev_reload` as an edited one does (#585).
- A Luau mod reads and changes inventories through `enshwick.inventory`:
  `slots`, `count`, `item_info`, `give`, `take`, `destroy_slot`,
  `move_slot` and `move_all`, the done function getting the `Outcome` as a
  table with `Done` and `OpError` by name. `Inventories::slots` and
  `Inventories::count` read an inventory on the server's game thread
  without a `Reader` (#581).
- A Luau mod calls another mod's call with `enshwick.caller(description)`,
  from the module `cargo enshwick call --luau` writes; the input's fields
  are numbers, booleans, entities and GUIDs, each checked against its
  layout hash (#577).
- Calls, described services: `#[call]` declares one function from a
  `repr(C)` input to an answer, `Load::serve_call` serves it and
  `Load::caller` gives a `Caller` that runs it from any thread
  (`services::Call`, `CallError`); `manifest!(calls: [..])` puts its schema
  into the manifest. `DescribedCall`, `Load::described_caller` and
  `Load::serve_described_call` do the same with bytes, for a runtime that
  knows a call from its schema. The loader matches callers by name, major,
  fields and sizes once every mod is initialised (`HostApi::serve_call`,
  `find_call`, `call`, `CallSpec`, ABI minor 95). The fake serves and calls
  them (`Installed::serve_call`, `call`, `served_calls`). A call's input
  and answer have no padding, which `Shape::PADDING_FREE` reports (#574).
- `Load::on_described_mod_event` and `Load::define_described_event`
  (`services::DescribedEvent`, `DescribedEmitter`) hear and send a mod
  event described at run time, its data as bytes in the definer's layout;
  `manifest!(events: [..])` puts the schema of each listed `#[event]` into
  the manifest, and `ModEvent::SCHEMA` and `DESCRIBED` carry it (#571).
- `load.fog_of_war()` returns the client's `FogOfWar`, which the loader
  copies as the game uncovers it: `FogOfWar::state`, `read` and `coverage`
  read what the player has uncovered, as a `FogState` and `FogImage`; the
  `fog_open` and `fog_read` entries and `FogInfo` (ABI 2.94) (#564).
- `Change::in_table` changes an item's count, chance or weight in one fill
  table alone, after its changes of every table; `Vanilla::loot_table`
  finds the table a container template rolls, with how many containers
  share it; a data pack's `loot.toml` takes `table = [...]` with the
  containers' template names. `FillTableLayout` and `template_table` read
  a template's name and table (#570).
- `Hold::for_world` holds the game for one world only
  (`mod-data/<id>/worlds/<key>/hold.txt`): the loader stops the game as
  that world starts to load without the mod, before its save is read, and
  on a build it leaves vanilla at start; `world_holds`, `held_worlds` and
  `WORLDS_DIR` read them. A data pack that raised a stack size now holds
  the worlds saved with it, not the whole data folder (#563).
- `Field::Station` and `Change::station` move a vanilla recipe to another
  workshop (`DataField::RECIPE_STATION`, ABI minor 93): the loader writes
  the recipe's workshop and lists it in the client's crafting menu at the
  new station alone, from the next start; a data pack's `recipes.toml`
  takes `station = "<station item>"`. `menu::move_recipes` and
  `recipe_workshops` do the same for a mod's own patches (#567).
- `Items::Backpacks` selects every backpack for a change of `Field::Slots`,
  which now reaches a backpack's own inventory too, for backpacks made
  after it (`DataSelect::BACKPACKS`, ABI minor 92); a data pack takes
  `items = "backpacks"`, and `ItemTraits::backpack_slots` reads a
  backpack's size (#566).
- `Load::extend_described_point` links into an extension point described at
  run time (`points::DescribedPoint`, `DescribedField`), the input and the
  answer as bytes in the owner's layout, as a script's schema gives them;
  the loader checks the layout hashes as for a typed link (#569).
- `Load::change_recipes` changes the output count, cost or time of every
  vanilla recipe a selection picks: `Recipes::Kind` by what the recipe
  makes, `Recipes::Workshop` by where it is made, read from the game's
  data by the loader (`DataSelect::RECIPE_KIND`, `DataSelect::WORKSHOP`,
  ABI minor 91); a data pack's `recipes.toml` takes `kind = [...]` and
  `workshop = [...]` for the same, and `RecipeKind::name` gives the names
  (#562).
- `Map::snapshot` takes the map as a `MapSnapshot` of players, Flame Altars
  with their bases, and markers, plain data for a process outside the game;
  `MapSnapshot::to_bytes` and `from_bytes` write and read it in a versioned
  format (`MAP_SNAPSHOT_FORMAT`) (#560).
- `script::game_events` lists every typed game event for script languages
  (`GameEventKind`); the game event structs, masks and values convert for
  scripts (a mask as its bit names, a value as its name) (#565).
- `load.map()` returns the `Map` of the game server: `Map::markers` and
  `Map::markers_in` list the world's map markers, each a `MapMarker` with
  its position, its `MapMarkerTypeId` (the key of the game's marker type
  registry) and its label's text tag; `Map::waypoint` reads the waypoint a
  player set (#557).
- The `world_quiet` entry answers whether a mod is on the server's game
  thread at a quiet moment while a world runs, where it may read live
  components (ABI 2.90) (#557).
- `Load::table_config` reads settings described by a `config::Schema` at
  run time, with the file, checks, stages, Mods screen and join values of a
  typed `Config`; `config::TableConfig::on_change` follows them, and
  `Schema::template` writes the file (#561).
- A pack's `pack.toml` declares settings in `[[setting]]` tables
  (`PackSetting`, `PackManifest::settings_schema`), checked as it is read (#561).
- `World::can_build` tells whether the server lets a player edit a box:
  `CanEditWorld`, and `CanEditBase` inside a building zone, as the game's
  terrain tools decide, plus two tests from the game's building cursor, the
  world's building area and strict no-build zones; a refusal is a
  `BuildRefusal` with the game's `CursorFlag` names (#547).
- `World::transaction` writes terrain edits as one transaction at the
  server's quiet moments, 64 bricks a step, and `World::undo` puts every
  brick it touched back, refusing when one has changed since;
  `World::transaction_status` follows it (#548).
- `WorldError::OutsideWorld` (`Status::OUTSIDE_WORLD`): voxel reads, terrain
  edits and transactions past the world's edge or above 1,024 metres are
  refused, where the game would read air (#548).
- `World::props_in` lists the props in a box, the things players placed
  from items, each with its `ItemId` and `WorldTransform`, told apart from
  the things a world comes with by the template their item places (#550).
- `World::capture` takes a region of up to `CAPTURE_TILES` reads of 32
  metres a side as a `Capture` of its voxels and props, counted from its
  corner; `Capture::rotated` turns it by quarter turns about the vertical
  and `Capture::translated` moves it (#550).
- `ItemId`, the game's number for an item, and `WorldTransform`, a
  position in metres with an orientation (#550).
- `Capture`, `VoxelBox`, `Voxel`, `VoxelMaterial`, `VoxelPos`, `Entity`,
  `ItemId`, `Prop` and `WorldTransform` implement serde's `Serialize` and
  `Deserialize`; a `VoxelBox` read must hold one voxel per place and end
  inside the world's coordinates (#550).
- `ItemData::placed_entity`, the GUID of the template a player places from
  the item, from `HostApi::item_info`; ABI minor 88 (#550).
- `Transaction::write_voxels`, `erase_block` and `place_block` write voxels,
  tear down building voxels and place building blocks inside a
  transaction, with the same undo; blocks and tear-downs raise the game's
  `BuildingPlaceEvent` and `BuildingTearDownEvent`. `VoxelBox::new`,
  `set` and `moved_to` build boxes to write (#551).
- `World::transaction_for` acts for a player: the loader checks the
  player's rights for every change before it writes, and a refusal shows
  as `TransactionStatus::NotAllowed`; the op kinds, records and
  `transaction_commit_for` are ABI minor 89 (#551).
- The conflict report lists code patches refused over another mod's
  bytes, vanilla values one mod's set overrides with both values, and
  components several mods write; the loader compares the game's code with
  the executable on disk while it starts and names the DLL or mod that
  changed it outside the API, after each load, `init` and `ready` (#555).
- A data pack's `items.toml` changes the stack size or container slots of
  every vanilla item of some categories (`category = ["Materials"]`), every
  item that stacks (`items = "stackable"`) or every container
  (`items = "containers"`), through the selections `Load::change_items`
  makes; `Pack::selections` lists them, and `ItemCategoryMask::NAMES` and
  `ItemCategoryMask::named` take the game's category names (#558).
- `Status::STATIC_HALF` (ABI minor 94), `WorldError::StaticHalf` and
  `FakeHost::static_half`: a write to the static half of a component
  type, the set-up data every entity of a template shares, is refused
  (#568).
- `Transaction::place_prop`, `remove_prop` and
  `remove_prop_discarding_state` place and remove props inside a
  transaction, with undo; `World::transaction_entities` lists the props a
  transaction placed. A prop that holds state a player would lose (items,
  growth, a production queue, assigned survivors, written text, fuel,
  logic wiring, a logic trigger) is never
  removed or taken away by an undo unless the mod opts in:
  `WorldError::HoldsState(PropState)` names what it holds. The op kinds,
  records and `transaction_entities` are ABI minor 96 (#552).
- `World::persists` tells whether a save keeps changes in a box: the
  game saves a world only inside its bases' zones, so props, blocks and
  terrain changed elsewhere are gone after a restart, a mod's as a
  player's. `HostApi::world_persists` is ABI minor 96 (#552).
- `WorldError::NotAProp` (`Status::NOT_A_PROP`, ABI minor 96): creatures
  placed from items (animals, pets, survivors) and flame altars are no
  props; prop removal refuses them in either mode (#552).

### Changed

- `#[point]` and `#[event]` refuse an input, answer or data with padding,
  as `#[call]` does, since a described link or listener reads every byte:
  add the bytes as fields. The example trading post's `price` gains a
  `count` (#587).
- `Map::markers` reads the markers the scene places from the game's data
  through the new `map_markers` entry and `MapMarkerInfo` (ABI 2.97), once
  per scene; `MapMarker` no longer names an entity (#573).
- An item a mod or pack changes by name keeps that change over its own
  selection of the same field, so a selection can leave out exceptions
  (#558).
- `Terrain::{add,dig,flatten}` write nothing and fail with
  `WorldError::NotLoaded` unless the whole area the edit can reach is
  loaded; the game would compute such an edit against air and merge it
  onto the ground once the area loads (#548).
- `World::entities` takes the world by value, as the other `World` calls
  do (#550).
- Item data (`Inventories::item_info`, `HostApi::item_info`) and the
  item checks of `World::props_in` and `Transaction::place_block` work from
  world start: the loader finds the item registry without waiting for a
  player to join (#551).
- `World::props_in` and `World::capture` leave out creatures placed from
  items (animals, pets, survivors) and flame altars, which are no props,
  and answer `WorldError::Missing` on a game build without their marks
  (#552).

### Fixed

- A Luau mod's answer to a point and its mod events take an enum over a
  64-bit integer, `usize` and `isize` included, as a number both ways;
  before, every such value was refused (#587).
- The loader's profile names the survivors feature `survivors`; it showed a
  mod id (#574).
- The loader and the fake leave a mod event subscription idle when it
  reads more bytes than the definer sends (#571).
- `Map::markers` listed no marker on a dedicated server, whose marker
  entities the entity walk does not find (#573).
- `World::component` and `World::get` read the static half of a component
  type, such as `FuelSetup`, as the template's set-up values; they gave the
  data of its dynamic half, `DynamicFuelSetup`, before (#568).

## [1.0.0-alpha.7] - 2026-10-26

### Added

- `load.voxels()` reads up to 64³ voxels of the server's world with
  `Voxels::read` and `Voxels::sample`, on the game thread at a quiet
  moment, as `VoxelBox` of `Voxel`s; `Status::NOT_LOADED` and
  `WorldError::NotLoaded` name a part of the world that is not loaded
  (#541).
- `Load::change_items` changes a stack size or container slots of every
  vanilla item a selection picks (`Items::Category`, `Items::Stackable`,
  `Items::Containers`), read from the game's data by the loader;
  `ItemCategoryMask` names every item category (#540).
- `Load::declare_change` declares a change of a vanilla value at init whose
  value the mod sets any time later through its `ChangeHandle`
  (`set`, `reset`); the loader merges it with every mod's and pack's
  changes and builds what it reaches again in place, so a stack size or
  chest size can follow a per-world setting (#542).
- The loader keeps every stack size above the game's that a world was saved
  with (`mod-data/enshwick/kept-stacks.toml`) and serves at least that size
  from the start, so lowering a size or removing the mod that raised it
  never cuts a saved stack; while any size is kept it holds the game on a
  build it would leave vanilla (#544).
- `script` describes the API for script languages beside the Rust items:
  `#[derive(Script)]` for types, `#[script(<part>)]` for the methods a script
  may call, a script entry for every loader event, and `NAMESPACES` (#543).
- A data pack folder with a `main.luau` reads its scripts:
  `PackFiles::scripts`, `SCRIPT_MAIN`, `SCRIPT_EXTENSION`,
  `DEFINITIONS_SUFFIX`, `MAX_SCRIPTS`, `MAX_SCRIPT_DEPTH` and
  `ReadPackError::TooManyScripts`; scripts count in the pack's hash (#545).

### Fixed

- Each mod handle has a scheduler queue of its own, so one copy of the API
  can run tasks for several packs and scripts (#543).

### Changed

- `ItemCategoryMask` lives in `content::categories`, beside the selections
  that use it, instead of `affixes` (#540).

## [1.0.0-alpha.6] - 2026-10-26

### Added

- `content::loot_tables` reads and changes the random loot table's stack
  sizes and every stack of a fill table; a data pack's `loot.toml` changes
  `stack_size`, `count`, `spawn_probability` and `weight` under the game's
  own names (#523).
- `altars::base_limit` names the most altar zones and bases the game groups
  now, and the zones its own grouping takes (#529).
- `ContainerKinds`, `ItemCategoryMask` and the event masks have a
  `const fn union`, so a combined set can be a `const`; `|` gives the same
  (#539).

### Changed

- The altar limit is a chain any mod joins: `Load::on_altar_limit` takes a
  filter that sees the Flame level, the game's own count and the count so
  far in an `AltarLimit` and changes `allowed`, in load order. The loader
  keeps every answer within the zones the game groups, and owns the
  raised maximum of 32 zones in 16 bases; `Load::raise_base_limit` puts it
  in force from `Mod::ready` on (#529).
- `World` is one pointer to what the mod resolved once, instead of 320
  bytes: a copy is cheap, and passing it by value or moving it into a
  closure no longer trips `clippy::large_types_passed_by_value`. Its
  methods take `self`, so calls read the same (#536).

### Removed

- `VANILLA_ALTARS_PER_FLAME_LEVEL`, `vanilla_altars`, `VANILLA_ALTAR_ZONES`
  and `RAISED_ALTAR_ZONES`: a filter reads the game's own count from
  `AltarLimit::vanilla`, and `altars::base_limit` names the zones (#529).

## [1.0.0-alpha.5] - 2026-10-26

### Added

- `Rate::RecipeOutput(kind)` multiplies what the recipes of each
  `RecipeKind` make, after every mod's own recipe patch;
  `RecipeEdit::scale_output_by` scales by a fraction and
  `RecipeKind::ALL` lists the kinds (#501).
- `progress::Skill` and `Load::skill_node` give the node of a skill the
  platform names on the running game build (#494).
- `game_events::EquipmentSlot`, the slot `EquipmentChanged` carries, and
  `inventory::OpError`, why an inventory operation failed, both named as
  the game names them (#494).

### Changed

- Altar zone sizes are a chain any mod joins: `Load::on_altar_zone` adds a
  filter that sees each altar's zone so far, the vanilla one first, in load
  order, and `ZoneSizes::changed` asks for a new sizing from any thread
  (#499).
- The loader owns the event loop, server loop and task worker hooks:
  `on_loop_wait`, `on_server_wait` and `cap_task_workers` keep their
  signatures but run through the host, handlers of several mods run in load
  order and the lowest worker cap wins; a fake host test runs them with
  `Installed::loop_wait`, `server_wait` and `task_workers`, no longer
  through `mid_hooks` or `run_at` (#486).
- Game settings, hit damage types and attack categories, experience
  sources, altar actions, equipment slots and inventory error codes resolve
  through engine ids and the game's constant names; no engine number is
  compiled into a mod (#494).
- `DamageTypes` and `AttackCategories` keep their bits private and combine
  with `|`; `EquipmentChanged::slot` is an `EquipmentSlot` and
  `OpResult::error` an `Option<OpError>` (#494).
- `World::writable_type` accepts the copies the game keeps for clients; a
  write to one is refused with `WorldError::Refused` (#494).
- Names of things the game names itself are the game's reflected names in
  Rust casing; the game settings enums read their values by the game's
  constant names (#506):

| Old | New |
| --- | --- |
| `game_events::DamageTypes` | `game_events::DamageTypeMask` |
| `DamageTypes::CUT, PIERCE, BLUNT` | `DamageTypeMask::PHYSICAL_CUT, PHYSICAL_PIERCE, PHYSICAL_BLUNT` |
| `DamageTypes::FIRE, ICE, SHROUD, LIGHTNING` | `DamageTypeMask::MAGICAL_FIRE, MAGICAL_ICE, MAGICAL_FOG, MAGICAL_LIGHTNING` |
| `game_events::AttackCategories` | `game_events::AttackCategoryMask` |
| `AttackCategories::AREA` | `AttackCategoryMask::AOE` |
| `game_events::ExperienceSource` | `game_events::ExperienceSourceType` |
| `game_events::AltarAction` | `game_events::FlameAltarActionType` |
| `AltarAction::SetSpawn` | `FlameAltarActionType::SetAsPreferredSpawnAltar` |
| `game_settings::Preset` | `game_settings::GameSettingsPreset` |
| `game_settings::Difficulty` | `game_settings::GenericDifficulty` |
| `game_settings::Amount` (`random_spawns`) | `game_settings::RandomSpawnerAmount` |
| `game_settings::Amount` (`aggro_pool`) | `game_settings::AggroPoolAmount` |
| `game_settings::StartleRepercussion` | `game_settings::TamingStartleRepercussion` |
| `Settings::player_health` | `Settings::player_health_factor` |
| `Settings::player_mana` | `Settings::player_mana_factor` |
| `Settings::player_stamina` | `Settings::player_stamina_factor` |
| `Settings::player_body_heat` | `Settings::player_body_heat_factor` |
| `Settings::player_diving_time` | `Settings::player_diving_time_factor` |
| `Settings::durability` | `Settings::enable_durability` |
| `Settings::starving` | `Settings::enable_starving_debuff` |
| `Settings::food_buff_duration` | `Settings::food_buff_duration_factor` |
| `Settings::hunger_to_starving` | `Settings::from_hunger_to_starving` |
| `Settings::shroud_time` | `Settings::shroud_time_factor` |
| `Settings::tombstone` | `Settings::tombstone_mode` |
| `Settings::glider_turbulence` | `Settings::enable_glider_turbulences` |
| `Settings::weather` | `Settings::weather_frequency` |
| `Settings::fishing` | `Settings::fishing_difficulty` |
| `Settings::mining_damage` | `Settings::mining_damage_factor` |
| `Settings::plant_growth` | `Settings::plant_growth_speed_factor` |
| `Settings::resource_drops` | `Settings::resource_drop_stack_amount_factor` |
| `Settings::factory_speed` | `Settings::factory_production_speed_factor` |
| `Settings::perk_recycling` | `Settings::perk_upgrade_recycling_factor` |
| `Settings::perk_cost` | `Settings::perk_cost_factor` |
| `Settings::experience_combat` | `Settings::experience_combat_factor` |
| `Settings::experience_mining` | `Settings::experience_mining_factor` |
| `Settings::experience_exploration` | `Settings::experience_exploration_quests_factor` |
| `Settings::random_spawns` | `Settings::random_spawner_amount` |
| `Settings::aggro_pool` | `Settings::aggro_pool_amount` |
| `Settings::enemy_damage` | `Settings::enemy_damage_factor` |
| `Settings::enemy_health` | `Settings::enemy_health_factor` |
| `Settings::enemy_stamina` | `Settings::enemy_stamina_factor` |
| `Settings::enemy_perception` | `Settings::enemy_perception_range_factor` |
| `Settings::boss_damage` | `Settings::boss_damage_factor` |
| `Settings::boss_health` | `Settings::boss_health_factor` |
| `Settings::pacify_enemies` | `Settings::pacify_all_enemies` |
| `Settings::startle` | `Settings::taming_startle_repercussion` |
| `Settings::day_length` | `Settings::day_time_duration` |
| `Settings::night_length` | `Settings::night_time_duration` |
| `Settings::curse` | `Settings::curse_modifier` |
- Typed game events and their fields take the game's reflected names;
  `Block`, `killer` and `killer_player` stay enshwick's (#518):

| Old | New |
| --- | --- |
| `game_events::Hit` | `game_events::HitEvent` |
| `Hit::attacker` | `HitEvent::root_source_id` |
| `Hit::source` | `HitEvent::source_id` |
| `Hit::target` | `HitEvent::target_id` |
| `Hit::root_target` | `HitEvent::root_target_id` |
| `Hit::weapon` | `HitEvent::weapon_pide_id` |
| `Hit::attack` | `HitEvent::attack_category` |
| `game_events::Died` | `game_events::EntityDiedEvent` |
| `Died::entity` | `EntityDiedEvent::dead_entity_id` |
| `game_events::LevelGained` | `game_events::LevelUpEvent` |
| `LevelGained::player` | `LevelUpEvent::player_entity_id` |
| `game_events::ExperienceGained` | `game_events::XpGainedEvent` |
| `ExperienceGained::player` | `XpGainedEvent::player_entity_id` |
| `game_events::CraftRequested` | `game_events::CraftRecipeEvent` |
| `CraftRequested::player` | `CraftRecipeEvent::crafting_operator_id` |
| `CraftRequested::station` | `CraftRecipeEvent::crafting_station_id` |
| `CraftRequested::recipe` | `CraftRecipeEvent::recipe_id` |
| `CraftRequested::amount` | `CraftRecipeEvent::recipe_amount` |
| `game_events::Crafted` | `game_events::CraftRecipeSuccessEvent` |
| `Crafted::workshop` | `CraftRecipeSuccessEvent::workshop_id` |
| `Crafted::recipe` | `CraftRecipeSuccessEvent::recipe_id` |
| `game_events::Interacted` | `game_events::AcceptOfferedInteractionEvent` |
| `Interacted::player` | `AcceptOfferedInteractionEvent::guest_entity_id` |
| `Interacted::target` | `AcceptOfferedInteractionEvent::host_entity_id` |
| `Interacted::offer` | `AcceptOfferedInteractionEvent::offer_id` |
| `game_events::Built` | `game_events::BuildingPlaceEvent` |
| `Built::item` | `BuildingPlaceEvent::tracking_item_id` |
| `game_events::TornDown` | `game_events::BuildingTearDownEvent` |
| `game_events::PickedUp` | `game_events::BuildingPickUpEvent` |
| `PickedUp::entity` | `BuildingPickUpEvent::picked_entity_id` |
| `game_events::AltarUsed` | `game_events::FlameAltarEvent` |
| `AltarUsed::player` | `FlameAltarEvent::player_entity_id` |
| `AltarUsed::altar` | `FlameAltarEvent::base_entity_id` |
| `AltarUsed::action` | `FlameAltarEvent::r#type` |
| `game_events::LootOpened` | `game_events::LootInteractionEvent` |
| `LootOpened::player` | `LootInteractionEvent::guest_id` |
| `LootOpened::container` | `LootInteractionEvent::host_id` |
| `LootOpened::take_all` | `LootInteractionEvent::loot_all` |
| `game_events::EquipmentChanged` | `game_events::HandleEquipmentSlotChangedEvent` |
| `EquipmentChanged::player` | `HandleEquipmentSlotChangedEvent::player_entity_id` |
| `EquipmentChanged::slot` | `HandleEquipmentSlotChangedEvent::equipment_slot` |
| `game_events::Revived` | `game_events::RevivedPlayerEvent` |
| `Revived::player` | `RevivedPlayerEvent::target_entity_id` |
| `Revived::by` | `RevivedPlayerEvent::source_entity_id` |
| `Block::player` | `Block::owner_id` |
- The other types, fields and constants the game names take the game's
  reflected names; the ones enshwick computes say so in their docs (#525):

| Old | New |
| --- | --- |
| `damage::DamageType` | `damage::DamageTypeNew` |
| `DamageType::Cut, Pierce, Blunt` | `DamageTypeNew::PhysicalCut, PhysicalPierce, PhysicalBlunt` |
| `DamageType::Fire, Ice, Shroud, Lightning` | `DamageTypeNew::MagicalFire, MagicalIce, MagicalFog, MagicalLightning` |
| `buffs::BuffKind` | `buffs::BuffSlotType` |
| `BuffKind::Terrain` | `BuffSlotType::TerrainDebuff` |
| `buffs::BuffId` | `buffs::BuffTypeId` |
| `BuffType::id, kind, duration, saved, hidden` | `BuffType::buff_type_id, slot, default_life_time, is_saved, hide_in_ui` |
| `Buff::id, entity, kind, duration` | `Buff::type_id, buff_entity_id, slot, life_time` |
| `knowledge::KnowledgeKind` | `knowledge::KnowledgeType` |
| `Known::kind, expected` | `Known::r#type, expected_flags` |
| `weather::FrontKind` | `weather::WeatherPhenomenonEffect` |
| `FrontKind::Clouds` | `WeatherPhenomenonEffect::None` |
| `affixes::Rarity` | `affixes::ItemRarity` |
| `affixes::Categories` | `affixes::ItemCategoryMask` |
| `Categories::INSTRUMENTS, FISHING_RODS` | `ItemCategoryMask::INSTRUMENT, FISHING_ROD` |
| `inventory::Category` | `inventory::InventoryCategory` |
| `Category::UNKNOWN` | `InventoryCategory::INVALID` |
| `ItemInfo::max_stack` | `ItemInfo::max_stack_size` |
| `content::types::ITEM_REGISTRY, RECIPE_REGISTRY, WORKSHOP_REGISTRY` | `content::types::ITEM_REGISTRY_RESOURCE, RECIPE_REGISTRY_RESOURCE, WORKSHOP_REGISTRY_RESOURCE` |
| `content::types::TEMPLATE, TEMPLATE_COLLECTION` | `content::types::TEMPLATE_RESOURCE, TEMPLATE_COLLECTION_RESOURCE` |
| `content::types::UI_IMAGE, UI_BUNDLE` | `content::types::UI_TEXTURE_RESOURCE, FB_UI_BUNDLE` |
| `content::items::Stat` | `content::items::ImpactUiValue` |
| `Stat::label, format` | `ImpactUiValue::loca_id, value_format` |
| `content::items::Meter` | `content::items::FuelSetup` |
| `Meter::max` | `FuelSetup::max_fuel_charges` |
| `changes::Field::MaxStack, Time` | `changes::Field::MaxStackSize, CraftingDuration` |
| `terrain::Material` | `terrain::TerrainTerraformingConfig` |
| `Material::id, item, health, flattens` | `TerrainTerraformingConfig::terrain_material, terrain_item, health_points, can_be_flattened` |
| `loot::Offer` | `loot::InteractionOfferRuntime` |
| `Offer::guest, accepted_at, disabled` | `InteractionOfferRuntime::guest_id, last_accept_time, is_disabled` |
| `Container::empty` | `Container::is_empty` |
| `effects::NpcOrder` | `effects::NpcCommandType` |
| `NpcOrder::GoTo` | `NpcCommandType::GoToPosition` |
| `TimeOfDay::day_length, night_length` | `TimeOfDay::day_time_duration, night_time_duration` |


### Removed

- `control_altar_zones`, `ZoneControl`, `ZoneSize` and `SetSizesError`
  (#499).
- `progress::AIRBORNE_ARCHITECT`, `OpResult::TOO_LARGE`,
  `OpResult::NO_ROOM`, `ExperienceSource::from_raw` and
  `AltarAction::from_raw` (#494).
- The game settings enums' `from_value` and `value` (#506).

## [1.0.0-alpha.4] - 2026-10-26

### Added

- `rates`: a mod declares a `Rate` with `Load::rate` and sets its factor;
  the loader scales experience by group, workshop speed, resource drops,
  comfort, skill points per level and loot stacks by the product of every
  mod's factor (#445).
- `Load::event_types()` lists every game event type the running game build
  has (#461).
- `RecipeView::kind()` and `RecipeKind` tell a building block, a roof,
  overgrowth or terrain from other recipes by the output item's data (#469).
- `i18n::MOD_NAME` and `i18n::MOD_DESCRIPTION`: a mod's texts give its name
  and description in the player's language on the Mods screen, in join
  notes, the console and the status summary (#470).
- A dedicated server runs lines typed into its console window or appended to
  `mod-data/enshwick/commands.txt`, as `enshwick ...` tools or as
  `<mod id> <action>` (#440, #452). The tools include `enshwick mods`,
  `world`, `entity`, `placed`, `reload`, `kick`, `ban` and `unban` (#455).
- A DLL in `mods/` without the Enshwick interface stays loaded as a native
  mod and is listed on the Mods screen and in `status.log` (#415).
- `logs/enshwick/report.md`, one file a player attaches to an issue (#418).

### Changed

- `enshwick` and `enshwick-gamedata` require the exact version of the
  crates they are released with, so an older `enshwick` never resolves a
  newer `enshwick-macros` (#484).

- A mod id without an author part is refused whatever ABI minor the mod was
  built for. Rebuild a mod built for ABI minor 69 or older with an
  `<author>.<name>` id (#436).
- Game events, content layouts and content types resolve through engine ids
  the loader maps to the running build; `content::types` are
  `ResourceType` handles (#460, #461).
- `rename_setting` and `remove_setting` take dotted keys and move a setting
  into or out of a table (#464).

### Removed

- `game_events::EVENT_TYPE_NAMES` and `Kind::TYPE_NAME` (#461).

## [1.0.0-alpha.3] - 2026-10-26

### Added

- Mod ids have an author part, `<author>.<name>`, each part of `[a-z0-9-]`,
  at most 64 characters; `abi::is_valid_id` checks one, and
  `cargo enshwick new` takes the new form (#378).
- `was: [...]` in `manifest!` for a renamed mod: it replaces its old ids,
  answers requirements and extension points named by them, and on its first
  start takes over the old id's settings file, texts and `mod-data` folder.
  `replaces: [...]` and `abi::is_valid_former_id` accept ids of the old form
  (#369, #378, #424).
- `Migration::take_setting` for a mod that folds another one in and takes its
  settings (#369).
- `points: [Type, ...]` in `manifest!`: a mod lists the extension points it
  defines, and their schemas go into its DLL. `cargo enshwick point` writes
  another mod's point definition from that DLL (#394).
- `#[config(group)]`: a setting that is a `Config` of its own becomes a table
  of the settings file, keyed `group.field` on the Mods screen and the
  console (#399).
- A list of up to 16 numbers with a range shows a slider per element on the
  Mods screen and takes `key[i]` on the console; `#[config(first = n)]` and
  the text `<key>.element` label the elements (#403, #425).
- `DamageCause::NAMED` lists every damage cause the API names (#400).
- `Texts::languages()` and `Texts::untranslated()` for a test that a mod's
  texts have no gaps (#397).
- The stub loads every DLL in `mods/chain/` before the loader, so another
  mod's own proxy DLL runs beside Enshwick (#414).

### Changed

- Game memory is read only as types valid for any bytes, through
  `enshwick::raw::read_at` and `read_ptr_at`. `abi::Headed` is an
  `unsafe trait` that requires `Zeroable` (#380).
- `loot::near` moved to `world::near` (#401).
- The fake host's builder is split by domain; `Installed::check_settings`
  returns `SettingsRefused` (#368).
- A number outside its range in a settings file is held to the range with a
  warning instead of refusing the whole file (#425).
- Of two files that declare one mod id, the highest version runs (#365).

### Removed

- `points::safes`, `points::survivors_per_altar`,
  `points::flame_altar_count` and `points::area_loot`: the API declares no
  mod's points. A mod that extended one writes its definition with
  `cargo enshwick point` (#394).
- The `enshwick-reflect` crate; its reader is `enshwick_gamedata::reflect`
  (#421).
- The probe and research mods moved to
  [devtools-mods](https://github.com/enshwick/devtools-mods) (#363).

## [1.0.0-alpha.2] - 2026-10-26

### Added

- A mod's actions run from the server's console as
  `<mod id> <action> <values>`, through `ActionCall::CONSOLE` (#336).

### Removed

- Chat commands: `commands`, `Reply`, `CommandContext`, `Load::add_command`,
  `Action::verbs` and `Actions::set_language`. Players and administrators
  use actions on the Mods screen, and servers the console (#336).

## [1.0.0-alpha.1] - 2026-10-26

The first version on crates.io, as `enshwick`, with `enshwick-macros`,
`enshwick-gamedata` and `cargo-enshwick` (#347).
