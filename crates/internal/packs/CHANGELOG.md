# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `sounds.toml` takes `[[voiceover]]` tables, a voiced line of the pack or
  new languages of a game line, and `[[music]]` tables, music by place,
  fog, indoors, battle and hours of the day.
- A `sounds.toml` takes every container value, `takes` for a sound of several files, its channels, gain and trim, and `[[change]]` and `[[replace]]` tables.

### Changed

- Its errors derive `script::ErrorKind`, so a mod's `#[script]` method may
  return them (#1300).
- **Breaking:** `PackError` is `#[non_exhaustive]` (#1295).
- A pack's `quest = true` reward follows every quest, as `Action::AnyQuest`.
- An `items.toml` change reads `max_stack` and `slots` only with the
  `unstable` feature; without it, the pack's reader names them as unknown
  fields. The loader builds the reader with the feature, so data packs keep
  both. Breaking.
- A pack's PNG icons are kept once per distinct image for the process
  (#1306).
- Needs Rust 1.100 (#1122).
- `Pack::selections` needs the `unstable` feature; without it, an item
  selection in `items.toml` is refused as one that changes nothing. Breaking
  (#1181).

## [1.0.0-alpha.17] - 2026-11-15

### Changed

- A pack id is only `<author>.<name>` (#1106).

## [1.0.0-alpha.16] - 2026-11-15

## [1.0.0-alpha.15] - 2026-11-14

### Added

- The crate: the packs domain, cut out of `enshwick-core`, the top domain,
  which builds on every domain below it but actions (#1055).
- `__load`, the method trait core's `Load` forwards to (#1055).

