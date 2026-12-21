# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change. What mod authors
see is in the changelog of `enshwick`.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `GameKnowledgeQueryResourceDb`, the game's knowledge query database.

### Changed

- `ShapeError` derives `script::ErrorKind`, so a mod's `#[script]` method
  may return it (#1300).
- Regenerate the typed API from server build 464 (Steam 27410843). Types and fields that the new build no longer describes are removed from the generated alpha API.
- Needs Rust 1.100 (#1122).

## [1.0.0-alpha.17] - 2026-11-15

## [1.0.0-alpha.16] - 2026-11-15

## [1.0.0-alpha.15] - 2026-11-14

### Changed

- A generated type's value in a script, `runtime::rows::Fields`, lives here
  (#1044).

