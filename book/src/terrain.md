<!--
type: how-to
description: Read the terrain materials of the server's world, and add, dig and flatten ground as the game's terraforming does, through the Terrain handle from init.
-->

# Terrain

[`load.terrain()`](https://github.com/enshwick/enshwick/blob/main/crates/internal/world/src/terrain.rs)
returns the
[`Terrain`](https://github.com/enshwick/enshwick/blob/main/crates/internal/world/src/terrain.rs)
of the server's world: the terrain materials, and adding, digging and
flattening ground as the game's terraforming does. It is `Copy`; get it
during `init` and move it into handlers, tasks and actions.

```rust
use enshwick::actions::{Action, Outcome};
use enshwick::terrain::Shape;

fn init(load: &mut enshwick::Load<'_>) -> Result<(), enshwick::Off> {
    let terrain = load.terrain();
    let world = load.world()?;
    let actions = load.actions(enshwick::i18n::Texts::default())?;
    actions.add(Action::new("level", "Flatten the ground around you").admins(), move |request| {
        let here = world.position(request.player.entity);
        let (Some(here), Some(fill)) = (here, terrain.materials().first().map(|m| m.terrain_material)) else {
            return Outcome::refused("You are nowhere");
        };
        Outcome::done(format!("{:?}", terrain.flatten(here, 6.0, fill, Shape::Round)))
    })
}
```

## From Luau

A Luau mod reaches the same calls through `enshwick.terrain`; here the
ground around each player who joins is flattened:

```luau
enshwick.on("PlayerJoined", function(player)
    local here = enshwick.world.position(player.entity)
    local fill = enshwick.terrain.materials()[1]
    if here and fill then
        enshwick.terrain.flatten(here, 6, fill.terrain_material, "Round")
    end
end)
```

## Ground and materials

The ground is made of voxels half a metre a side, each of a material. A
material is air, a terrain material with an id from 1 to 127, or a building
material. Built pieces are never touched by these edits. `materials()` lists
the terrain materials of the running game. For each it gives:

- the voxel id
- the item digging it yields, as an item id (see [items](content/items.md))
- the game's hardness category
- a voxel's health against tools
- whether a player's tool can flatten it

A mod that wants dirt or stone finds the material whose item is the dirt or
stone item.

## Add a terrain material of your own

`load.add_terrain_material(new)` adds a terrain material during `init` and
returns its voxel id for this run. The material is a copy of one of the
game's, named by voxel id in `like`. It takes that material's look and every
rule `new` does not change. The call is unstable: it needs the `unstable`
feature and may change in any release ([Stability](stability.md)).
`NewTerrainMaterial` can change these rules:

- the item digging it yields (`terrain_item`, by the item's GUID)
- the game's hardness category, from 0 (soft) to 5 (unbreakable)
  (`hardness`)
- a voxel's health against tools, 1 or more (`health_points`)
- whether a player's tool can flatten it (`can_be_flattened`)

```rust
use enshwick::content::{Guid, Id};
use enshwick::terrain::NewTerrainMaterial;

fn tar_sand(load: &mut enshwick::Load<'_>, sand: u8, tar: Guid) -> Result<u8, enshwick::Off> {
    let new = NewTerrainMaterial::new(Id::new("you.sands:tar-sand"), sand)
        .terrain_item(tar)
        .health_points(7);
    load.add_terrain_material(new)
}
```

In Luau, `enshwick.terrain.add_terrain_material` takes the same fields as
a table, at the top level of `main.luau`:

```luau
local tar_sand = enshwick.terrain.add_terrain_material({
    id = "you.sands:tar-sand",
    like = 9,
    health_points = 7,
})
```

The game leaves 11 terrain ids free, 117 to 127. Mods' materials take them
in load order, and the twelfth is refused with its reason in the log. The
voxel id holds for one run only. Saves name each voxel's material by the
GUID of its [content id](concepts/ids.md), so a world can give the material
another id in the next run. Keep the id that `add_terrain_material` returns,
and place the material with it. `materials()` lists the new material once a
world runs.

The loader serves the material's rules and effects on the server and on
clients, and on clients the look of `like`. Only a mod of both sides
(`side = "both"`) may add one, since a client draws only the materials it
serves. A server-only mod that asks is turned off. A mod turned off
after it added a material leaves that material its id, as a copy of its
fallback.

The game sends voxels to clients as their ids, so a client must name each
id as the server does. The server lists the ids it serves in its Steam
rules (`enshwick.terrain`), and a hosting client lists them in its lobby. A
joining client takes that list before it connects. A material of its own
mods keeps its rules at the host's id. A removed mod's material that the
client never had becomes a copy of the fallback the host names. When the
client leaves, its own ids come back for the next game it hosts.

A client mod that the server does not run is turned off at the join, but
it took its ids when the game started. A mod of the server's loaded after
it then has another id on the client than on the server. A dedicated
server's join is refused with a dialog that names the extra mods (error
E3002). Turn them off and restart the game. A client that cannot take the
server's ids, such as a list its game build does not read, is refused with
the same error. A hosted game cannot refuse a client before it connects.
The client joins with the host's ids, and the player reads a note. That
mod reads a wrong id until the game restarts.

A material of a mod's own has the game's default behaviour in water, and a
texture of its own is not offered.

### A world without the mod

A world may hold a mod's material and load without the mod. The ground of
that material then loads as its fallback: `like`, or the game's material
set with `fallback`. The loader keeps every material a mod ever added, with
its fallback, in `mods/enshwick/clones.toml`; keep that file. Once the mod
is back, the ground is the mod's material again. The fallbacks take the
free ids that mods' materials leave. Past 11 materials of mods and removed
mods together, the last ones load as air. Each world records the materials
it was served in `<stem>-mod-data/enshwick/terrain.toml` beside its save.
A dedicated server places the materials that the worlds of its save folder
held first. A client that hosts a game learns its world only after the
game reads its terrain, so it places them in the record's order. A joining
client takes the server's ids, so its own record does not matter there.

A server without Enshwick loads that ground as air, and its next save keeps
the loss.

## Edits

Every edit changes the ground at once and clients see it; the save keeps
it only inside a base ([What a save keeps](#what-a-save-keeps)). Positions
are in metres, and no axis may be below 0. A radius or a height is above 0
and up to `MAX_RADIUS` (16 metres). Smaller edits, up to about 8 metres,
keep the game's frame short. `Shape::Round` is a disc or a sphere,
`Shape::Square` a square or a cube.

| Call | What it does | Returns |
| --- | --- | --- |
| `add(at, radius, height, material, shape)` | adds a mound of the material, `radius` across and `height` high at its middle, as a shovel does | the volume added, m³ |
| `dig(at, radius, shape, protect)` | digs out the terrain in the sphere or cube. A material in `protect` stays. The dig stops at the first half-metre shell that meets it, as a pickaxe stops at rock it cannot break | the volume removed, m³ |
| `flatten(at, radius, material, shape)` | levels the ground to the height of `at`: ground above goes, gaps below fill with the material | whether anything changed |

`terrain.dry()` gives the same terrain for edits that only count. Each
returns what it would change and changes nothing. A mod uses it to see
whether there is ground somewhere or how much an edit would take.

Each call fails with a [`WorldError`](world.md#writing-components):

| Error | When |
| --- | --- |
| `BadArgs` | a radius, height, position or material is out of range |
| `OutsideWorld` | the edit reaches past the world's edge or its qualified height |
| `NotLoaded` | part of what the edit can reach is not loaded |
| `WrongThread` | the call runs off the game thread |
| `Missing` | no world runs |

The server holds only some parts of the world in memory. An edit elsewhere
writes nothing, since the game would compute it against air. A mound would
be counted whole and a dig would remove nothing. The game would then merge
the result onto the ground once it loads. Asking starts loading the area,
so the same edit works again a second or so later.

A player's shovel and pickaxe also check where the player may build. They
take the cost, give the loot and experience and keep an undo. These edits do
none of that, so a mod adds what it needs. It may use
[altar zones](altars.md) and [inventory transactions](inventories.md). For
an undo, write the edits as a transaction.

## Transactions and undo

Unstable: needs the `unstable` feature and may change in any release
([Stability](stability.md)).

`world.transaction()` starts a `Transaction`: edits of the world the loader
writes as one and can take back as one. Three of its calls take the same arguments as the `Terrain` calls:

- `terrain_add`
- `terrain_dig`
- `terrain_flatten`

`commit` hands the edits to the loader and returns a `TransactionId`. Any thread may
commit.

```rust
use std::sync::Mutex;

use enshwick::actions::{Action, Outcome};
use enshwick::terrain::Shape;
use enshwick::world::TransactionId;

static LAST: Mutex<Option<TransactionId>> = Mutex::new(None);

fn init(load: &mut enshwick::Load<'_>) -> Result<(), enshwick::Off> {
    let world = load.world()?;
    let actions = load.actions(enshwick::i18n::Texts::default())?;
    actions.add(Action::new("moat", "Dig a moat around you").admins(), move |request| {
        let Some([x, y, z]) = world.position(request.player.entity) else {
            return Outcome::refused("You are nowhere");
        };
        let moat = [[8.0, 0.0], [-8.0, 0.0], [0.0, 8.0], [0.0, -8.0]]
            .into_iter()
            .fold(world.transaction(), |moat, [dx, dz]| {
                moat.terrain_dig([x + dx, y - 2.0, z + dz], 3.0, Shape::Square, &[])
            });
        match moat.commit() {
            Ok(id) => {
                *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(id);
                Outcome::done("Digging")
            }
            Err(why) => Outcome::refused(format!("{why}")),
        }
    })?;
    actions.add(Action::new("unmoat", "Fill the last moat in").admins(), move |_| {
        let last = LAST.lock().unwrap_or_else(|e| e.into_inner()).take();
        match last.map(|id| world.undo(id)) {
            Some(Ok(())) => Outcome::done("Filling"),
            Some(Err(why)) => Outcome::refused(format!("{why}")),
            None => Outcome::refused("No moat to fill"),
        }
    })
}
```

The loader writes the edits in order on the server's game thread between
steps. It aims at 64 bricks of 8³ voxels (4 metres a side) a step. So a
large transaction spreads over several steps instead of weighing on one.
64 is a target, not a cap: an edit is never split. So an edit that touches
more bricks runs whole in a step of its own, and a step may write 80 or
100.
On a dedicated server with no player, one transaction held eight digs of
6 metres, 57,512 voxels. It was written over 20 steps and undone over 19.
A world step took 5.9 ms on average (18 ms for the slowest twentieth).
Steps came every 51 ms against 48 ms idle.
Before an edit writes, the loader keeps every brick it can touch, 1 KiB a
brick. `world.transaction_status(id)` tells where a transaction stands:

| Status | Meaning |
| --- | --- |
| `Pending` | queued, or written in part |
| `Applied` | written whole; it can be undone |
| `Undoing` | its undo is queued or written in part |
| `Undone` | undone, or dropped before it wrote anything |
| `Failed(why)` | stopped at an edit it could not write or read back; what it wrote stays and can be undone |
| `NotAllowed(why)` | the server refused the player it acts for, before it wrote anything |
| `Expired` | its undo data was dropped; it can no longer be undone |
| `UndoRefused(why)` | the last undo stopped, keeping what it put back; ask again later |

Before it writes anything, a transaction checks that its whole region lies
inside the world and is loaded. If not, it fails with `OutsideWorld` or
`NotLoaded`, and the world is as it was. The check starts loading the area.
So the same transaction committed again a second or so later can pass.
Once the loader has met the running world, a commit with an edit past its
edge is refused at once with `OutsideWorld`. A region can still unload while
a large transaction is under way. The transaction then stops before the next
edit, and an undo takes back what it wrote.

`world.undo(id)` drops a queued transaction. It takes back one written in
whole or in part, putting every brick back as it was, newest edit first. It
too writes at 64 bricks a step. Clients see the undo, and the save keeps it,
as any edit. Before it writes, the undo checks that every brick still holds
what the transaction left there. It checks each brick again right before
writing it back. If a player, another mod or a later transaction has changed
one, the undo stops. The status then turns `UndoRefused` with `Refused`.
A conflict found before the first write means nothing was written. A
conflict found later stops the undo at that brick, and the bricks it already
put back stay. Either way it may be asked again once the conflict is gone.
Part of the region not loaded refuses the undo before it writes. A column
that unloads during the undo makes it wait. After about 3,600 steps it stops
with `NotLoaded`. An undo stopped this way may be asked again. Undo
overlapping transactions newest first.

The loader keeps up to 64 MiB of undo data, 65,536 bricks, over all
transactions. Past that, the oldest written transactions lose theirs and
turn `Expired`. A transaction holds up to 1,024 edits. It may touch no more
bricks than the cap. A commit, or an undo, is refused while queued work holds
the cap. The loader remembers the newest 4,096 transactions; the status of
an older one is `None`. When the world ends, queued work fails with
`Missing` and written transactions turn `Expired`.

### Blocks and voxels

A transaction also writes voxels and building blocks, with the same undo:

| Call | What it does |
| --- | --- |
| `write_voxels(&block)` | writes a `VoxelBox` over its box: air, ground and building voxels alike, each with its fill |
| `erase_block(min, size)` | tears down the building voxels of a box; the ground stays |
| `place_block(shape, material, at)` | places a building block as a player's building tool does |

```rust
use enshwick::ItemId;
use enshwick::voxels::{VoxelPos, Voxels};
use enshwick::world::{Player, World, WorldTransform};

fn copy_up(world: World, voxels: Voxels, from: VoxelPos) -> bool {
    let Ok(block) = voxels.read(from, [16, 16, 16]) else {
        return false;
    };
    let [x, y, z] = from.to_array();
    let copy = block.moved_to(VoxelPos::new(x, y + 32, z));
    world.transaction().write_voxels(&copy).commit().is_ok()
}

fn wall_for(world: World, player: &Player, shape: ItemId, stone: ItemId, at: [f64; 3]) -> bool {
    let [x, y, z] = at;
    (0..4)
        .fold(world.transaction_for(player), |wall, step| {
            let at = WorldTransform::at([x + 2.0 * f64::from(step), y, z]);
            wall.place_block(shape, stone, at)
        })
        .commit()
        .is_ok()
}
```

`VoxelBox::new` builds a box of voxels, and `set` changes one.
`moved_to` gives the same voxels at another corner. So a box read in one
place pastes somewhere else. A voxel's kind must be the one its material
names.

`place_block` takes the shape's item, which has a `VoxelBlueprintItem`.
It also takes the material's item, whose `ChangeVoxelData` places a building
material. Anything else is refused at commit. So is a position outside the
world's voxel range: not finite, below 0, or at 2^29 metres
(`Voxel::END` voxels) or more on an axis. The block is centred on the
transform's position. Its orientation is kept in quarter turns, as the
game keeps it. As a player's building tool does, it writes over air. It also
writes over ground and building voxels softer than `Unbreakable`, and leaves
the rest. It takes no cost from anyone. `place_block` raises the game's
`BuildingPlaceEvent`. `erase_block` raises its `BuildingTearDownEvent`. So
the game's listeners and other mods see the change. `write_voxels` raises no
event.

### Props

`place_prop(item, at)` places a prop as a player places one from an item.
The prop is the template the item places. It stands at the transform and
keeps the item it came from. The game's `BuildingPlaceEvent` tells its listeners, and its
`LogicEntityPlacedEvent` for a switch or another logic prop. An item that
places nothing is refused at commit, and so is a position outside a block's
voxel range. A prop is in the world from the step
after the one that placed it; `world.transaction_entities(id)` lists the
props a transaction placed and still holds.

`remove_prop(entity)` removes a prop as the game tears one down, without
loot, and raises the game's `BuildingTearDownEvent`.

```rust
use enshwick::ItemId;
use enshwick::Entity;
use enshwick::WorldError;
use enshwick::world::{HeldState, TransactionId, TransactionStatus, World, WorldTransform};

fn swap_chest(world: World, old: Entity, chest: ItemId, at: [f64; 3]) -> Option<TransactionId> {
    world
        .transaction()
        .remove_prop(old)
        .place_prop(chest, WorldTransform::at(at))
        .commit()
        .ok()
}

fn why_not(world: World, id: TransactionId) {
    if let Some(TransactionStatus::Failed(WorldError::HoldsState(state))) = world.transaction_status(id) {
        if state.holds(HeldState::Inventory) {
            enshwick::info!("the chest still holds items");
        }
    }
}
```

The loader never loses a player's things without being asked. A prop
**holds state** when a prop placed again from its item would not have
what it has now:

| State | What it is |
| --- | --- |
| `Inventory` | items in any of its slots, its linked inventories included: a chest's contents, a station's materials and outputs |
| `Growth` | a plant: any plant, as the loader cannot tell the level it starts at |
| `FactoryStation` | a recipe running or waiting in a production station |
| `NpcBed` | a survivor assigned to a bed |
| `StoreAssociatedNpcIds` | survivors assigned to a station |
| `CustomPlayerString` | text a player wrote on a sign |
| `Fuel` | fuel a player put in a prop that does not refill itself, such as a barrel or a station. It is more charges than a fresh one starts with |
| `LogicGraphNodeConnected` | a switch, plate or other logic prop wired to other logic |
| `LogicGraphTrigger` | a logic trigger prop, as the loader cannot tell a player's settings from its item's |

A switch's on or off and a container's Quick Stash setting are settings a
player sets again in a moment, and do not count. Nor does the water in a
well or a rain barrel: it refills on its own, whatever a player took.

`remove_prop` refuses a prop that holds state: the transaction fails with
`WorldError::HoldsState(state)`, naming the kinds, before it writes
anything. So removing a plant or a logic trigger always needs the
destructive mode. Empty a chest first, with the inventory API. Or use
`remove_prop_discarding_state(entity)`, which removes the prop anyway. It
loses what the prop held for good:

- the items
- the plant and its growth
- the queue
- the survivors' places
- the text
- the fuel
- the wiring
- a trigger's settings

A removal takes two steps. In the first the loader checks the prop and
keeps players from it. They cannot open it, move items in or out, sort it
or dismantle it. Quick Stash is turned off for a magic chest, the only
container it fills. Quick Stash is then put back as the player left it. In the second
step the loader checks the prop again and only then asks the game to remove it. If anything landed
in it meanwhile, the removal fails with `HoldsState` and the prop stays,
open to players again.

A transaction that places props is `Applied` once they stand in the
world, usually a step after the place. The loader notes then what a fresh
prop starts with: a logic trigger's settings and a plant's level.

#### Waiting for a placed prop

To act on a placed prop, such as to fill a chest, wait with
`world.when_settled(id, within, handler)`. The loader runs the handler on
the game thread after the step that ends the transaction's run. The mod
neither polls nor subscribes a tick. Written whole, the status is
`Applied` and the props it placed stand in the world. The loader waits up
to 3,600 steps for a prop to appear. A prop still absent then, or one whose
state does not read, still counts as `Applied`. Any other end runs the
handler after its step too. A large transaction spread over steps is
waited for whole. The handler gets a `Settled`: the status and the props
the transaction placed. Its `standing()` gives the first prop once the
transaction was written whole. What another end means is the mod's to
decide. One case is `Failed(NotLoaded)`, which the same changes committed
again a second later may pass. Once `within` passed, the handler gets the
transaction as it stands, still `Pending` perhaps. When a hosted game ends,
the handler runs at once with the transaction failed or expired. It never
runs in the next game.

```rust
use std::time::Duration;

use enshwick::world::{World, WorldTransform};
use enshwick::{ItemId, WorldError};

fn place_chest(world: World, chest: ItemId, at: [f64; 3]) -> Result<(), WorldError> {
    let id = world.transaction().place_prop(chest, WorldTransform::at(at)).commit()?;
    world.when_settled(id, Duration::from_secs(10), |settled| match settled.standing() {
        Some(chest) => enshwick::info!("chest {chest:?} stands"),
        None => enshwick::warn!("no chest: {:?}", settled.status),
    })
}
```

From Luau the status is a string for each status without a reason:

```luau
local function place_chest(chest: number, at)
    local id = enshwick.world.transaction():place_prop(chest, at):commit()
    enshwick.world.when_settled(id, 10, function(settled)
        local whole = settled.status == "Applied" or settled.status == "Expired"
        if whole and settled.props[1] then
            enshwick.log.info(`chest {settled.props[1]} stands`)
        end
    end)
end
```

An undo keeps to the same rule. It takes a placed prop away only while it
holds no state, a trigger's settings and a plant's level as they first
were. A chest it placed may get items, a plant may grow or a player may set
a trigger. Once that happens, the undo stops with `UndoRefused(HoldsState(…))` and the
prop stays; empty it and ask again. A plant that grows into its next stage
becomes a new entity, which an undo no longer finds. Like a removal, an
undo keeps players from the props it takes away for the step before.

An undo brings a removed prop back from its item, at its place. It does so
only when the removal took no state with it. A prop that held state and was
removed with `remove_prop_discarding_state` stays removed. The undo is
refused the same way. An undo also refuses to bring a prop back
where another like it now stands.

Creatures placed from items, animals, pets and survivors, and flame
altars, which own a base, are no props:

- `props_in` and `capture` leave them out.
- `place_prop` refuses an item that places a creature or an altar, since
  placing an altar founds a base.
- `remove_prop`, in either mode, fails with `WorldError::NotAProp`.

The entity calls reach them.

### What a save keeps

The game saves a world only inside its bases, the flame altars' build
zones. A prop placed, a block written or terrain changed anywhere else is
gone after a restart, whoever made it, a mod or a player.
`world.persists(min, max)` tells whether a save keeps a box: it lies
wholly inside one base's zone, half a metre in from its edges. A corner
the engine's fixed point cannot hold is refused, as
[Positions](ecs.md#positions) bounds it.

```rust
use enshwick::ItemId;
use enshwick::world::{TransactionId, World, WorldTransform};

fn place_to_keep(world: World, chest: ItemId, at: [f64; 3]) -> Option<TransactionId> {
    let [x, y, z] = at;
    if !world.persists([x - 1.0, y, z - 1.0], [x + 1.0, y + 2.0, z + 1.0]).ok()? {
        return None;
    }
    world.transaction().place_prop(chest, WorldTransform::at(at)).commit().ok()
}
```

### For a player

`world.transaction_for(&player)` starts a transaction for a player. Before
it writes anything, the loader checks that the server lets the player edit
the box of every change. The check is the one `world.can_build` does. A
prop's box is its item's placement box, turned with it. A refusal fails the
transaction with `NotAllowed(why)`, and nothing is written. The check runs
at the transaction's first step on the game thread, never at the commit,
so `commit` succeeds and `transaction_status` tells. The building events
name the player as the owner. A transaction from `world.transaction()` acts for the
mod itself: it checks no rights, and its events name no owner.

## Reading voxels

[`load.voxels()`](https://github.com/enshwick/enshwick/blob/main/crates/internal/world/src/voxels.rs)
returns the `Voxels` of the server's world, which read the ground and the
building blocks voxel by voxel without changing them. A `VoxelPos` is a
voxel's index on each axis from the world's corner. Each step is half a
metre, with y up. `VoxelPos::from_metres` finds the voxel holding a world
position.

```rust
use std::ops::ControlFlow;
use std::time::Duration;

use enshwick::voxels::{VoxelMaterial, VoxelPos};

fn init(load: &mut enshwick::Load<'_>) -> Result<(), enshwick::Off> {
    let voxels = load.voxels();
    let corner = VoxelPos::from_metres([2048.0, 60.0, 2048.0])
        .ok_or_else(|| enshwick::Off::new("the landmark lies outside the world"))?;
    load.scheduler()?.every(Duration::from_secs(60), move || {
        if let Ok(block) = voxels.read(corner, [8, 8, 8]) {
            let built = block
                .iter()
                .filter(|(_, voxel)| matches!(voxel.material(), VoxelMaterial::Building(_)))
                .count();
            enshwick::info!("{built} voxels built at the landmark");
        }
        ControlFlow::Continue(())
    });
    Ok(())
}
```

`read(min, size)` returns a `VoxelBox`. It holds up to `READ_MAX` voxels,
a box of 64 a side. `sample(at)` reads one voxel. Each voxel has a material:

- `Air`
- `Terrain(id)`, with the id `materials()` lists
- `Building(id)`

Each voxel also has a fill from 0 to 255, which shapes the surface between
voxels. The game does not name the fill, so the name is Enshwick's. A box is
read in the order x, then y, then z. `VoxelBox::get` finds a voxel by its
place, and `iter` walks them all with their places.

The server holds only some parts of the world in memory. A read of a box
that is not wholly loaded fails with `NotLoaded` and starts loading it.
About a second later the same read returns the real ground. Every read can
pull an area into memory, so a mod reads where it needs to and never
sweeps the world. A box past the world's edge or its qualified height
fails with `OutsideWorld`. The edge is read from the running grid. The
height comes from the solid world's archive dimensions only when a single
zero-origin root matches that grid horizontally, with an additional
4,096-metre safety ceiling. If the root cannot be identified safely, the
historical limit of 1,024 metres stays. These bounds do not guarantee that
a location is buildable. An empty box,
one larger than `READ_MAX` or one past 2³⁰ voxels on an axis is `BadArgs`.
A read costs one lock and one copy for each 4-metre brick it touches.
Reads, like edits, need a quiet moment: inside a step, from a filter or a
hook, they fail with `WrongThread`.

Where each call works is in
[What may be called where](concepts/threads.md#what-may-be-called-where).

## Hearing every voxel edit

`load.on_voxels_changed(handler)` calls `handler` after the step for each
write of the server's world voxels. That covers a player digging, shaping or
building, and the game's own changes. It also covers the terrain edits and
transactions of mods. Each `VoxelEdit` has:

- its `source`, who wrote it: `Game` or a mod
- the box the game wrote, `min` and `size`
- its `changes`: every voxel that changed, with its place, the voxel before
  and the voxel after

A mod's write is `ThisMod` to the mod that wrote it and `OtherMod` to the
others.

The game writes a whole box at a time, aligned to its 4-metre bricks and
larger than the edit. So the loader reads the box before the game writes
it, and hands over only the voxels that differ. An undo and a transaction's
`write_voxels` write brick by brick, one edit each; a write that changes
nothing raises none. Data packs write as the game. On a client it runs
while the client hosts a game.

On a game build without the write, the handler never runs, and the log and
the Mods screen say why. A box over 128 voxels a side, or past 262,144
changed voxels waiting in one step, is not raised; the log counts it.

A mod can keep edits the save drops: the save keeps changes only inside a
base ([What a save keeps](#what-a-save-keeps)). It stores the changes it
hears, then puts them back once the world runs again. It reads a box over
them, which loads that part of the world. It then writes the box back with
`write_voxels`. Its own replay comes back as edits whose source is
`ThisMod`, which it skips.

```rust
use std::sync::Mutex;

use enshwick::WorldError;
use enshwick::voxels::{EditSource, VoxelChange, VoxelPos, Voxels};
use enshwick::world::{TransactionId, World};

static KEPT: Mutex<Vec<VoxelChange>> = Mutex::new(Vec::new());

fn init(load: &mut enshwick::Load<'_>) -> Result<(), enshwick::Off> {
    load.on_voxels_changed(|edit| {
        if edit.source != EditSource::ThisMod {
            let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
            kept.extend(edit.changes.iter().copied());
        }
    })
}

fn replay(world: World, voxels: Voxels, min: VoxelPos, size: [u32; 3]) -> Result<TransactionId, WorldError> {
    let mut block = voxels.read(min, size)?;
    for change in KEPT.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        block.set(change.at, change.after);
    }
    world.transaction().write_voxels(&block).commit()
}
```

The first read of a part of the world not in memory fails with `NotLoaded`
and starts loading it. The same read about a second later returns the
ground as the save has it. No player needs to be near. `ChunkLoaded`
does not tell when a box can be read, but `TerrainPageLoaded` does
([Hearing the terrain load and unload](#hearing-the-terrain-load-and-unload)).
So on a dedicated server a mod reads once, which starts the load, and
replays when that page's event comes. A game a client hosts raises no page
events, so there a mod tries again from a
[scheduled task](concepts/threads.md#what-may-be-called-where) until the read
answers. A mod keeps what it stores in its
[world store](state.md), beside the save.

From Luau the call is `enshwick.voxels.on_voxels_changed(fn)`, and the
source is a string:

```luau
enshwick.voxels.on_voxels_changed(function(edit)
    if edit.source ~= "ThisMod" then
        enshwick.log.info(`{#edit.changes} voxels changed`)
    end
end)
```

While a mod listens, every write of the world's voxels costs one more box
read inside the game's write. It also costs a comparison of the box's
voxels. The read took 300 nanoseconds for the loader's own writes on a
dedicated server. It took 0.6 to 1.5 microseconds for a player's dig or
added soil on a client that hosted a game. The loader hooks the write only when a mod listens, so
without one it costs nothing.

`on_voxels_changed` is stable; the transactions a replay writes with need
the `unstable` feature ([Stability](stability.md)).

## Hearing the terrain load and unload

The server keeps the ground in memory by page, a square of the world 128
metres a side on server build 26430253. It loads a page when a read needs
it. When memory runs short, it drops the page used least lately. Both
happen with players near or not.

`TerrainPageLoaded` and `TerrainPageUnloaded` tell a mod about each page
after the step, on the game thread. Their `TerrainPageData` names the page:

- `x` and `z`: its column and row in the world's grid of pages, from 0 at
  the world's corner
- `size`: its side in metres

A page spans `x * size` to `(x + 1) * size` metres along x. It spans the
same along z, at every height. The pages are those of the finest voxels,
the ones `Voxels` reads, and the name "page" is Enshwick's.

A read of a page that just loaded usually answers. One that still gets
`NotLoaded` tries again at a later step. A mod that keeps edits outside the
bases writes them again when their page loads:

```rust
use enshwick::events::{TerrainPageLoaded, TerrainPageUnloaded};

fn init(load: &mut enshwick::Load<'_>) -> Result<(), enshwick::Off> {
    load.on::<TerrainPageLoaded>(|page| {
        let (x, z) = (page.x * page.size, page.z * page.size);
        enshwick::info!("the ground from {x} m, {z} m is back: write its kept edits again");
    })?;
    load.on::<TerrainPageUnloaded>(|page| {
        enshwick::info!("page {},{} left memory", page.x, page.z);
    })
}
```

From Luau the events are the same:

```luau
enshwick.on("TerrainPageLoaded", function(page)
    enshwick.log.info(`page {page.x},{page.z} is back`)
end)
```

A page can turn more than once in a session, so a mod replays on every
load. A page that turns twice in one step raises both
events, in order. The events come only on a dedicated server; a client
that hosts a game raises neither. On a game build without them, they stay
off, and the log and the Mods screen say why.

The loader hooks the page cache only while a mod listens. A step in which
pages turned then costs about 9 microseconds to find them, and about 28
for 80 turns. Other steps cost nothing. A step raises at most 8,192 pages;
the log counts any past that.

## Capturing a region

Unstable: needs the `unstable` feature and may change in any release
([Stability](stability.md)).

`world.props_in(a, b)` lists the props whose position lies in a box
between two corners in metres. Props are the things players placed from
items, such as chests, beds and torches. Each `Prop` has:

- its entity
- the `ItemId` it was placed from (its `UsedItem`)
- a `WorldTransform` with its position in metres and its orientation, a
  quaternion x, y, z then w with y up

A prop is told apart by its template, the one its item places. So the
notes and animals a world comes with are not props, even where they carry
an item. The call walks every entity with a `UsedItem`, so call it now and
then, not every step. While no world runs, a box holding things to check
fails with `Missing`.

`world.capture(a, b)` takes the region between two voxels, both included,
as plain data. The result is a `Capture` with its voxels and its props. Both
are counted from the region's lowest corner, its `origin`. The call reads
the voxels in tiles of up to 64 voxels, 32 metres, a side, counted from that
corner. It takes at most `CAPTURE_TILES`, 16 tiles. That fits a region of
128 by 128 metres and 32 high, or a cube of 64 metres. A larger region fails
with `BadArgs` before any read. A tile read took 2.4 to 3.1 milliseconds on a
server copy under Rosetta and Wine. So a capture holds the game thread for
at most about 50 milliseconds. A mod captures a bigger region in parts, one
per step or scheduler task, and keeps them together itself. `NotLoaded` and
`OutsideWorld` come from the reads. A region not wholly loaded fails after
every tile has started loading, so a second try a moment later finds it.

```rust
use std::ops::ControlFlow;
use std::time::Duration;

use enshwick::voxels::VoxelPos;
use enshwick::WorldError;
use enshwick::world::Capture;

fn init(load: &mut enshwick::Load<'_>) -> Result<(), enshwick::Off> {
    let world = load.world()?;
    let corner = VoxelPos::new(7_200, 1_680, 2_880);
    let far = VoxelPos::new(7_231, 1_699, 2_911);
    let mut tries = 0;
    load.scheduler()?.every(Duration::from_secs(1), move || {
        tries += 1;
        match world.capture(corner, far) {
            Ok(shed) => {
                let turned: Capture = shed.rotated(1);
                let next_door = turned.translated([40, 0, 0]);
                enshwick::info!(
                    "{} props, {:?} voxels, to paste at {:?}",
                    turned.props().len(),
                    turned.size(),
                    next_door.map(|capture| capture.origin()),
                );
                ControlFlow::Break(())
            }
            Err(WorldError::NotLoaded) if tries < 5 => ControlFlow::Continue(()),
            Err(why) => {
                enshwick::warn!("no capture: {why}");
                ControlFlow::Break(())
            }
        }
    });
    Ok(())
}
```

`rotated(quarter_turns)` turns a capture about the vertical. Each quarter
turn takes the +x side to +z as seen from above; negative turns go the
other way. The region keeps its corner: a box 32 voxels wide and 20 deep
turns into one 20 wide and 32 deep. Voxels move to their turned places.
Props turn their positions and orientations with them. A voxel holds no
direction of its own, so nothing else changes. A turned orientation comes
with w at or above zero, so four quarter turns give back the same numbers
within rounding. `translated(by)` moves the
origin by a number of voxels on each axis, and is `None` once the corner
would leave the world's coordinates. Both are pure: they change only the
capture, never the world. A capture implements serde's `Serialize` and
`Deserialize`. So a mod can keep it in any format serde writes.
