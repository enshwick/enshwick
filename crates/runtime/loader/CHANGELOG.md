# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- The rebind and setting client commands, which the Mods screen's page
  makes through its own key capture and field, and the quit command, which
  posts the game's own quit at the main menu. A rebind or setting whose
  page closes before the screen takes it ends unavailable, and a quit is
  cancelled when play starts or a join or host runs before it posts.

### Changed

- Doc examples build entities with `Entity::from_raw`, never the hidden
  `Entity::from_engine` (#1300).
- Builds entities, headed structs and stat rows through the API's
  constructors (#1295).
- The player's slot read, the worn equipment read and the prop state read
  walk an inventory's links through the API's one shared walk. The player's
  slot read and the worn equipment read now read past an empty link, as the
  game's own setup check does, instead of stopping at it (#1287).
- The window commands and the Mods screen's changes share one desk for the
  asks a draw of the loader's interface acts on.
- `CommandAction::MoveItem` names no inventory beside its slots, so the
  server runs the move.
- `CommandAction::Trash` writes an item transfer of type `Destroy`, which
  the server runs as a plain destroy, in place of the item action `Trash`,
  which it runs only for some items.
- Back on the Mods screen no longer writes a menu action byte the game's
  action query never reads, so it needs one table entry fewer.
- The loader builds on windows-sys 0.101 (#1349).
- Every timer of the loader reads one millisecond clock (#1296).
- A registry first sealed while the loader links its parts logs where, and
  fails a debug build there (#1296).
- Tests that need the game's files are ignored by default and fail without
  their variable when run with `--run-ignored` (#1296).

### Fixed

- `CommandAction::Equip` of an item moved out of the equipment inventories
  with `MoveItem` puts it back: the game's equipment slot still names that
  item's new slot, so its own request moved the item onto itself and the
  command timed out. Such an equip is now a move back into the equipment
  slot the item left, while that slot is empty and holds nothing else; a
  server mod sees it as an item transfer, not an equip.
- Resolve the native pickup data layout from reflection, keeping the legacy layout fallback where the nested type is absent.
- Derive the voxel height from a unique solid, zero-origin resource that matches the running grid. Retain the conservative fallback when the bounds cannot be resolved.
- A stack the backpack deletes, an inventory transfer of type `Destroy`,
  reaches the item filters as a trash, so a refusal on `Trash` keeps it, as
  the game's salvage already did.
- A change kept for a file another program holds and given up after 10
  minutes is no longer lost in silence: the Mods screen names the file, each
  administrator online is told in chat, and a mod whose world settings file
  it was hears its settings change and reads the file's text again.
- Chat mutes and mod key bindings go back to what their file holds when
  the loader gives up on a change kept for a held file, so the game no
  longer keeps a change the Mods screen calls lost (#1306).
- An equip of an item the player moved out of an equipment slot by hand
  puts it back even when no mod read the slots at the time (#1306).
- A world call refused for a malformed argument reaches the mod as
  `WorldError::BadArgs` (#1306).
- A world whose mod folders belonged to another world, and of which one folder
  could not be renamed aside, renames back the folder it renamed first. The
  worlds' mod folders then turn off until the game restarts, and the player is
  told that "world mod folders" are off, so no world reads another world's mod
  settings or data. Holds on a world still stop the game, and mods still read
  its save. A folder another program holds is tried again for about a second
  first. A taken `.old-<date>-<time>` name gets `-2` on, and a stamp with every
  name taken counts as a folder that cannot be renamed (#1294).
- After a step with more than 1024 destroy requests, the next step's end checks
  every item data record against the world, once the game has destroyed those
  entities, so no value stays on an entity id the game gives to a new entity
  (#1294).
- Saved stat modifiers whose write failed are written again at the next save
  (#1294).
- Content mods serve is kept up to 3072 contents or 512 MiB in all; past that
  `content_serve` answers `REFUSED` for the rest of the process. Serving no
  longer copies every served content's entry, and the content request reads
  only a request count and array that lie in readable memory, else passes the
  call to the game (#1294).
- `inventory_submit` answers `BUSY` while 4096 requests wait (#1294).
- The log writes its queued lines before the shutdown goes on and before a
  crash report, so the last lines are not lost (#1294).
- A panic in the settings watch turns off only the loader's settings watch or
  the world settings watch, not both, and the thread goes on (#1294).
- The held chests' Quick Stash turns off again after a save whose save link
  panicked (#1294).
- The knowledge queue, the world's terrain materials record and the mod record
  are not written when their text does not serialize, instead of being
  replaced by an empty file (#1294).
- The loader's own file writes on the game thread wait about 30 ms per step for
  a file another program holds, not a second, so the game does not stall for
  seconds. The writes at the shutdown and of the final save wait the full
  second, as no later save writes what they keep (#1294).
- `HostApi::teleport` refuses a target outside the box the world's scene
  keeps players in with `Status::OUTSIDE_WORLD`, where a player sent to the
  2^31 metre edge of the fixed point had crashed the joined client. The box
  comes from the scene's `SceneResource`, read from the game's archive once
  per scene after the first server step; a teleport before that read ends
  answers `Status::NOT_LOADED`. Where the box does not read (a build without
  its layout, a scene a mod serves), only the fixed point bounds a teleport,
  and an entity that is gone answers `Status::MISSING` before its target is
  checked (#1299).
- The game event subscriptions seal in the seal phase, not in their part's
  link, so no other part's link sees them open (#1296).
- A control rebound, a mod setting changed or a chat mute set while another
  program holds its file no longer freezes the game for up to about 2 s: the
  write waits about 30 ms, then a thread of its own writes the latest text once
  the file is let go, and the game's end writes what still waits (#1297). A
  read-only file still refuses the change at once; a file held for 10 minutes,
  or written by another program once let go, keeps its own text.
- A setting change that waits for a held file shows in the Mods screen, the
  mod's reads and what a server sends its players (#1297).

