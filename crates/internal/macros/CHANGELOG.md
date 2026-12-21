# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each entry names the pull request that made the change.

## [Unreleased]

## [1.0.0] - 2026-12-21

### Added

- `#[derive(ErrorKind)]` names an enum's variant or a struct's type as the
  kind a script reads, a raw name without its `r#`, and derives on an enum
  without variants (#1300).

### Changed

- `#[script]` takes an `impl Into<T>` parameter as `T` from a script
  (#1295).
- **Breaking:** `declare_mod!` builds its manifest through a hidden
  constructor, as `Manifest` is `#[non_exhaustive]` (#1295).
- Needs Rust 1.100 (#1122).

## [1.0.0-alpha.17] - 2026-11-15

### Changed

- `declare_mod!` exports the ABI version as a `u16` and its ready answers a
  `Status`; a mod id is only `<author>.<name>` (#1106).

## [1.0.0-alpha.16] - 2026-11-15

## [1.0.0-alpha.15] - 2026-11-14

### Added

- Every attribute and derive macro takes the hidden argument
  `crate = "path"`, which names the crate its expansion reaches in place of
  `::enshwick`, for the API's internal crates (#1044).

### Fixed

- `derive(Script)` badges the impls it writes in the API's own crates with
  the `unstable` feature when they build with `--cfg enshwick_docs`; a mod's
  crate gets no badge (#1077).
- `#[hook]` catches its body's panic through `host::caught`, so a panic
  whose payload panics again on drop no longer reaches the game (#1075).
- `#[hook]` and `detour!` run their body through one helper, so both keep
  the same panic policy (#1075).

## [1.0.0-alpha.14] - 2026-11-09

### Changed

- **Breaking:** `#[derive(Script)]` hands a choice and a unit variant to a
  script as `Value::Name` and reads one back from a name or a string;
  `#[enshwick::script]` calls callbacks with `&mut [Value]` and takes its
  arguments from one, as `script::Callback::call` now does (#989).

## [1.0.0-alpha.13] - 2026-11-07

## [1.0.0-alpha.12] - 2026-11-05

### Changed

- `#[enshwick::script]` describes init calls on `Load`, objects, contexts and
  adapters a script calls by the Rust name, and `#[derive(Script)]` takes
  `#[script(name = "...")]` on a type and `#[script(default)]` on a field
  (#928).
- **Breaking:** `#[enshwick::config]` takes `file = "name"` and always reads
  missing keys from `Default`; the stage attributes (`startup`, `runtime`,
  `client`, `sync`, `restart`) and the `default` argument are refused with
  why (#917).
- **Breaking:** `#[point]`, `#[call]`, `#[event]` and `#[service]` take
  `export`, which writes the declaration's `.enshpt` entry; a declaration
  without it ships nothing. `exports` in `[package.metadata.enshwick]` takes
  `content:<name>` and `stat:<name>` alone, and `declare_mod!` writes the
  head as schema format 2 with them (#883).

- **Breaking:** `declare_mod!` and `declare_test_mod!` take no `points`,
  `events` or `calls` lists. `#[point]`, `#[event]` and `#[call]` without
  `of` write their schemas through `__schema_entry!` when the crate's mod
  owns and exports them, and another mod's in a test build only;
  `__declare_exports!` takes a `__private::Manifested` (#868).

- **Breaking:** `texts!()` refuses an empty text in any language. It takes
  every language rule from `Language::REQUIRED` and names the languages a
  key lacks. Its error for different values lists each language's values.
  A key's constant doc shows the key's text in every language (#839).

- **Breaking:** `texts!()` and `declare_mod!` refuse a texts key without a
  text in each language of `Language::REQUIRED`, `en` and `uk` (#838).

- **Breaking:** `declare_mod!` embeds and checks the crate's
  `src/texts.toml` and hands it to `__declare_exports!`, which takes it as
  a third argument; `test::declare_mod!` takes `texts = "<path>"` (#827).

- **Breaking:** a required dependency's `deps::<alias>::id` from `deps!` is
  no longer `const`: it asks the loader and returns `Result<Id, Off>`, `Off`
  for a name the dependency does not export. An optional one's returns
  `None` for such a name (#798).

### Added

- `texts!()`, a constant per key of the crate's `src/texts.toml`, checked
  when the crate builds (#827).

- `#[config]`, which declares a settings struct: serde's derives through the
  API's serde, unknown keys refused and `Config` (#795).

- **Breaking:** `#[derive(Config)]` refuses a struct without
  `#[serde(deny_unknown_fields)]` (#795).

- `exports` in `[package.metadata.enshwick]`, the local names other mods may
  use, which `declare_mod!` puts into the manifest; a listed point, event or
  call missing from it fails the build (#783).

- `declare_mod!` and `declare_test_mod!`, which build a mod's manifest from
  its `[package.metadata.enshwick]` table (#759).

- `id!`, the content id `<mod>:<name>` of a local name, with the mod id
  from the same table (#766).

- `deps!`, a module per dependency alias of the same table, and `of = <alias>`
  with local names on `#[call]`, `#[point]`, `#[service]` and `#[event]`
  (#773).

- `deps!` also writes `deps::vanilla`, the running game's content by its
  debug names; the table refuses a dependency with the alias `vanilla`
  (#780).

### Removed

- **Breaking:** the `reload` key of `[package.metadata.enshwick]` is gone;
  `declare_mod!` refuses a table that still has it, and writes no
  `enshwick_mod_shutdown`. Delete the key (#912).

## [1.0.0-alpha.11] - 2026-10-28

### Changed

- Released beside `enshwick` 1.0.0-alpha.11, which pins it exactly; no
  changes of its own.

## [1.0.0-alpha.10] - 2026-10-28

### Changed

- Released beside `enshwick` 1.0.0-alpha.10, which pins it exactly; no
  changes of its own.

## [1.0.0-alpha.9] - 2026-10-27

### Changed

- Released beside `enshwick` 1.0.0-alpha.9, which pins it exactly; no
  changes of its own.

## [1.0.0-alpha.8] - 2026-10-27

### Changed

- `#[point]` and `#[event]` fail the build on padding in a point's input or
  answer or an event's data, with the message `#[call]` gives (#587).

### Fixed

- A `#[script]` method whose closure parameter lends its argument (`&T`)
  hands the script a copy instead of failing to compile (#581).

## [1.0.0-alpha.7] - 2026-10-26

Released beside `enshwick` 1.0.0-alpha.7, with no changes of its own.

## [1.0.0-alpha.6] - 2026-10-26

Released beside `enshwick` 1.0.0-alpha.6, with no changes of its own.

## [1.0.0-alpha.5] - 2026-10-26

Released beside `enshwick` 1.0.0-alpha.5, with no changes of its own.

## [1.0.0-alpha.4] - 2026-10-26

Released beside `enshwick` 1.0.0-alpha.4, with no changes of its own.

## [1.0.0-alpha.3] - 2026-10-26

### Added

- `manifest!` takes `was: [...]` for a renamed mod (#369) and
  `points: [...]` for the extension points a mod defines (#394), and checks
  that a mod id has an author part (#378).
- `#[point]` writes `Point::SCHEMA`, and `#[derive(Shape)]` writes the
  schema names and types with their doc comments; `#[point]` refuses a type
  a schema cannot describe (#394).
- `#[config(group)]` for a table of settings (#399) and `#[config(first = n)]`
  for the number of a list's first element (#425).

## [1.0.0-alpha.2] - 2026-10-26

### Removed

- Chat command generation for actions (#336).

## [1.0.0-alpha.1] - 2026-10-26

The first version on crates.io (#347).
