<!--
type: explanation
description: The items of enshwick::typed come from one game build's reflection data. Most game updates need nothing from a mod; the rest turn off one type alone.
-->

# Typed types across game builds

The items of `enshwick::typed` come from one game build's reflection data, and
a game update can change any type. Most changes need nothing from a mod; the
rest turn off one type alone.

## Why most changes need nothing

An item holds no offsets, sizes or enum numbers. It reads and writes a value
by the game's field and constant names, through the running build's own
reflection. A field that moves or an enum constant that changes its number
reads as before, with no change to the mod.

## What each kind of change does

| The new build                          | What a mod built before it sees                                                   |
| -------------------------------------- | --------------------------------------------------------------------------------- |
| adds a type, field or enum constant    | nothing changes; the constant reads as `Other` until the mod is rebuilt           |
| moves a field or renumbers a constant  | nothing changes                                                                   |
| removes a type or one of its fields    | that type turns off alone, with a warning that names the build and the field      |
| changes a field's type                 | that type turns off alone when the value no longer reads as the item              |
| renames a type with the same layout    | the type resolves under its new name                                              |
| renames a field                        | that type turns off alone, as for a removed field; a rebuilt mod gets the new name |

A type turns off when a handle resolves it at `init`. The handle reads a value
of the running build's type as its item, with each integer at the largest
value its width holds. A field the item needs and the build lacks fails there,
and so does an integer field the build made wider than the item's. The handle returns the reason, and the
mod decides whether to go on without that type.

## How a rename is decided

A rename is data, never a guess. When `cargo xtask compat pin` meets a new build,
it compares the two builds' types. A removed type and an added type count as
one renamed type only under three conditions. Their layouts match exactly,
they hold a field or enum constant, and neither has another match. The same
holds for a field at one offset with one type. Every other
case counts as a removal and an addition. Renames go into
`typed/renames.toml` of `enshwick-gamedata`, and the loader resolves an old
type's name under its new one.

## How a new build gets its items

`cargo xtask compat pin --old <old exe> --new <new exe>`, in the Enshwick
repository, prints what the new build
changed in the covered types. With `--write` it also writes the typed API
again. That run also keeps a snapshot of the new build's types in the game
data folder that `--data` or `ENSH_GAMEDATA` names, outside the repository.
It refuses to run without that folder. The report marks what needs a person.
One case is a type that changed its kind, base, inner type or roles, or its
size other than by added fields. The other is a rename the table cannot
decide. A release of the API crate then carries the
new items.

The items follow the newest build and may change in any release, as
[everything `unstable` holds](../stability.md#what-unstable-holds) does. A
type or field the new build removed is gone from them, so a mod that used it
no longer compiles against that release.
