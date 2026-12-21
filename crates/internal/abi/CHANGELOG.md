# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `ClientCommand::REBIND`, `ClientCommand::SET_SETTING`, `ClientCommand::QUIT`,
  the fields `ClientCommand::key` and `ClientCommand::key_slot`,
  `ClientCommand::MAX_SETTING` and `ClientCommandStatus::CHANGE_REFUSED`.
- The contract's `VALID` calls, with arguments a host takes, which the
  loader's and the fake host's tests compare as they compare the zeroed
  calls (#1296).

### Changed

- Its errors derive `script::ErrorKind`, so a mod's `#[script]` method may
  return them (#1300).
- Doc examples build entities with `Entity::from_raw`, never the hidden
  `Entity::from_engine` (#1300).
- **Breaking:** the headed structs and `HostApi` are `#[non_exhaustive]`;
  `headed!` and `Headed::blank()` build a headed struct outside the crate.
  The ABI version stays 1.0 and the layout file is rewritten in place (#1295).
- **Breaking:** `Entity`'s field is private and `Entity` has no `Default`;
  `Entity::from_raw` builds one and refuses 0 (#1295).
- **Breaking:** a script that passes 0 as an entity gets a `BadArgs` error
  (#1295).
- Until the ABI's release, a layout change keeps ABI 1.0 and rewrites the
  golden file; from the release on, an append takes the next minor.

