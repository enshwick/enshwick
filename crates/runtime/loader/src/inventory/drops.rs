//! Loose item stacks mods drop on the ground, on the server's game thread
//! between steps.
//!
//! A drop is the game's generic pickup template, spawned with the item's
//! `PickupItem` among its initial components, as the game spills loot (server
//! 26430253, `sys.random_pickup_loot_spawner`): the template carries the
//! model setup, the interaction offer any player takes it by, gravity and
//! `DoNotSave`, and `sys.pickup_item_setup` fills the rest from the item.
//!
//! The template is found by its name, which reads every template's name
//! from the archive, about a tenth of a second on a dedicated server: the
//! loader reads it on a thread of its own as a dedicated server links or a
//! client starts hosting, before the world loads, and only a drop asked for
//! before the read ends waits for the rest of it.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use enshwick_core::abi::{DropRequest, Side, SpawnRequest};
use enshwick_core::affixes::ItemRarity;

use crate::engine::fuse::{Fuse, Off};
use crate::engine::loader::Loader;

/// The template the game spills loose loot with.
const TEMPLATE: &str = "Base_LootPickup_Generic_Gravity";
/// The component a pickup holds its item in.
const PICKUP: &str = "keen::ecs::PickupItem";
const RUNTIME_PICKUP: &str = "keen::ecs::DynamicRuntimePickupItem";
const PICKUP_DATA: &str = "keen::ecs::PickupItemData";

/// The pickup template and where the reflected pickup component keeps its fields.
#[derive(Debug, Clone, Copy)]
struct Layout {
    template: [u8; 16],
    hash: u32,
    size: usize,
    item: usize,
    level: usize,
    narrow_level: bool,
    rarity: usize,
    amount: usize,
}

/// The pickup's layout, read once for the process off the game thread; a
/// failure stays, as the reflection and the archive it comes from do.
#[derive(Debug)]
struct Reading {
    started: AtomicBool,
    layout: OnceLock<Option<Layout>>,
}

static READING: Reading = Reading::new();

/// The switch of the item drops, off once the pickup does not read.
static DROPS_FUSE: Fuse = Fuse::new("item drops");

impl Reading {
    const fn new() -> Self {
        Self {
            started: AtomicBool::new(false),
            layout: OnceLock::new(),
        }
    }

    /// Runs `read` on a thread of its own, unless a read started before, on
    /// the game build named `build`.
    fn start(
        &'static self,
        build: &'static str,
        read: impl FnOnce() -> Result<Layout, ReadLayoutError> + Send + 'static,
    ) {
        if self.started.load(Ordering::Acquire) || self.started.swap(true, Ordering::AcqRel) {
            return;
        }
        crate::engine::off_thread::read(DROPS_FUSE.feature(), read, move |read, took| {
            self.finish(read, took, build);
        });
    }

    /// Keeps `read` for the process, then logs it and turns drops off on a
    /// failure: kept first, so a drop waiting in [`Reading::layout`] wakes
    /// even if the log panics.
    fn finish(
        &self,
        read: Result<Layout, ReadLayoutError>,
        took: std::time::Duration,
        build: &str,
    ) {
        let why = match read {
            Ok(layout) => {
                let _first = self.layout.set(Some(layout));
                None
            }
            Err(why) => {
                let _first = self.layout.set(None);
                Some(why)
            }
        };
        match why {
            None => crate::log!(
                INFO,
                "item drops ready: the pickup read in {} ms off the game thread",
                took.as_millis()
            ),
            Some(why) => DROPS_FUSE.turn_off(&why.off(build)),
        }
    }

    /// The layout, waiting for a read [`Reading::start`] began, so a drop
    /// right after the world loads waits out the rest of the read instead
    /// of failing; `None` when the read failed.
    fn layout(&self) -> Option<&Layout> {
        self.layout.wait().as_ref()
    }
}

/// Starts reading the layout as a dedicated server links, long before its
/// world loads, so a drop in a `WorldLoaded` handler does not wait.
pub(crate) fn link(loader: &'static Loader) {
    if loader.side == Side::SERVER {
        start(loader);
    }
}

/// Starts reading the layout, as a dedicated server links or a client
/// starts hosting a game.
pub(crate) fn start(loader: &'static Loader) {
    READING.start(&loader.build.name, move || read_layout(loader));
}

fn read_layout(loader: &Loader) -> Result<Layout, ReadLayoutError> {
    let (info, layout) = reflected(&loader.reflection)?;
    let template = match crate::engine::archive::vanilla(loader).map(|v| v.template(TEMPLATE)) {
        Ok(Ok(guid)) => guid.0,
        why => return Err(ReadLayoutError::Template(format!("{why:?}"))),
    };
    Ok(Layout {
        template,
        hash: crate::engine::world::type_hash(info.va()).ok_or(ReadLayoutError::Type)?,
        ..layout
    })
}

/// The pickup component the build spawns and where it keeps its fields, as
/// its reflection lays them out; the template and type hash stay unset.
fn reflected<'a>(
    reflection: &'a enshwick_gamedata::reflect::Reflection<'_>,
) -> Result<(&'a enshwick_gamedata::reflect::TypeInfo<'a>, Layout), ReadLayoutError> {
    use enshwick_gamedata::reflect::LookupError;
    // Newer builds spawn the dynamic component containing PickupItemData,
    // not the static PickupItem (which no longer holds an itemId).
    // Only absence permits the legacy path; ambiguity is not absence.
    let (info, fields, base, narrow_level) = match reflection.type_info(RUNTIME_PICKUP) {
        Ok(info) => {
            let data = reflection.type_info(PICKUP_DATA)?;
            let mut found = info.fields().iter().filter(|f| f.name() == "data");
            let (Some(held), None) = (found.next(), found.next()) else {
                return Err(ReadLayoutError::Field("data"));
            };
            if held.type_name() != Some(PICKUP_DATA) {
                return Err(ReadLayoutError::Field("data"));
            }
            let at = held.offset();
            if data.size() == 0
                || at
                    .checked_add(u64::from(data.size()))
                    .is_none_or(|end| end > u64::from(info.size()))
            {
                return Err(ReadLayoutError::Field("data"));
            }
            (info, data, at, true)
        }
        Err(LookupError::Missing(_)) => {
            let info = reflection.type_info(PICKUP)?;
            (info, info, 0, false)
        }
        Err(why) => return Err(why.into()),
    };
    // A field whose type the build widened or narrowed would take its
    // neighbour's bytes: each must hold what pickup writes into it.
    let field = |name: &'static str, width: u32| {
        let mut found = fields.fields().iter().filter(|f| f.name() == name);
        let (Some(held), None) = (found.next(), found.next()) else {
            return Err(ReadLayoutError::Field(name));
        };
        let size = held
            .type_name()
            .and_then(|ty| reflection.type_info(ty).ok())
            .map(enshwick_gamedata::reflect::TypeInfo::size);
        let at = held.offset();
        if size != Some(width)
            || at
                .checked_add(u64::from(width))
                .is_none_or(|end| end > u64::from(fields.size()))
        {
            return Err(ReadLayoutError::Width {
                field: name,
                at,
                size,
                width,
            });
        }
        base.checked_add(at)
            .and_then(|at| usize::try_from(at).ok())
            .ok_or(ReadLayoutError::Field(name))
    };
    let layout = Layout {
        template: [0; 16],
        hash: 0,
        size: usize::try_from(info.size()).map_err(|_| ReadLayoutError::Type)?,
        item: field("itemId", 4)?,
        level: field("level", if narrow_level { 1 } else { 4 })?,
        narrow_level,
        rarity: field("rarity", 1)?,
        amount: field("pickupAmount", 2)?,
    };
    if !layout.valid() {
        return Err(ReadLayoutError::Type);
    }
    Ok((info, layout))
}

impl Layout {
    /// All written fields must fit without overlapping.
    fn valid(&self) -> bool {
        let mut fields = [
            (self.item, 4),
            (self.level, if self.narrow_level { 1 } else { 4 }),
            (self.rarity, 1),
            (self.amount, 2),
        ];
        fields.sort_unstable_by_key(|&(at, _)| at);
        let mut end = 0;
        for (at, width) in fields {
            if at < end {
                return false;
            }
            let Some(next) = at.checked_add(width) else {
                return false;
            };
            if next > self.size {
                return false;
            }
            end = next;
        }
        true
    }
}

/// Why the pickup's layout does not read on this build.
#[derive(Debug, thiserror::Error)]
enum ReadLayoutError {
    /// The reflection lacks the pickup type.
    #[error(transparent)]
    Reflection(#[from] enshwick_gamedata::reflect::LookupError),
    /// The pickup type has no hash or size the loader can use.
    #[error("pickup has no usable type hash, size or non-overlapping layout")]
    Type,
    /// A field is missing or more than one carries its name.
    #[error("pickup field {0} missing, ambiguous or invalid")]
    Field(&'static str),
    /// A field's type is not as wide as what a drop writes into it.
    #[error("pickup field {field} at {at} holds {size:?} bytes, not {width} or outside its type")]
    Width {
        field: &'static str,
        at: u64,
        size: Option<u32>,
        width: u32,
    },
    /// The template is not found by its name in the game's data.
    #[error("{template}: {0}", template = TEMPLATE)]
    Template(String),
    /// The read panicked.
    #[error("the read of the pickup panicked")]
    Panicked,
    /// No thread could be started for the read.
    #[error("no thread to read the pickup")]
    Thread,
}

impl ReadLayoutError {
    /// Why drops are off on the build named `build`: a fault of the read
    /// itself, or a pickup the build does not give.
    fn off(&self, build: &str) -> Off {
        let feature = DROPS_FUSE.feature();
        match self {
            Self::Panicked | Self::Thread => Off::fault(feature, &self.to_string()),
            _ => Off::build(
                feature,
                build,
                "its pickup",
                &format!("does not read: {self}"),
            ),
        }
    }
}

impl crate::engine::off_thread::ReadFailure for ReadLayoutError {
    const PANICKED: Self = Self::Panicked;
    const THREAD: Self = Self::Thread;
}

/// The pickup bytes for `request`, or `None` for a malformed layout or a
/// count, level or rarity the game does not hold.
fn pickup(layout: &Layout, request: &DropRequest) -> Option<Vec<u8>> {
    let amount = u16::try_from(request.count).ok().filter(|&n| n != 0)?;
    let rarity = u8::try_from(request.rarity)
        .ok()
        .filter(|&r| ItemRarity::from_raw(r).is_some())?;
    if !layout.valid() {
        return None;
    }
    let level = request.level.to_le_bytes();
    let level = if layout.narrow_level {
        // Do not truncate a level that this build cannot represent.
        u8::try_from(request.level).ok()?;
        &level[..1]
    } else {
        &level[..]
    };
    Some(crate::world::spawns::bytes(
        layout.size,
        &[
            (layout.item, &request.item.get().to_le_bytes()),
            (layout.level, level),
            (layout.rarity, &[rarity]),
            (layout.amount, &amount.to_le_bytes()),
        ],
    ))
}

/// Why a drop did not happen.
#[derive(Debug, thiserror::Error)]
pub(crate) enum DropError {
    /// The pickup did not read on this build.
    #[error("the pickup does not read on this build")]
    Unread,
    /// A count of none or past a pickup, or an unknown rarity.
    #[error("the drop request is malformed")]
    BadRequest,
    /// The item's data did not read: the game has no such item, or the
    /// build, the registry or the world to read it is missing.
    #[error(transparent)]
    Item(#[from] crate::content::item_info::ItemInfoError),
    /// The server's world, unreadable now.
    #[error(transparent)]
    World(#[from] crate::engine::world::WorldError),
    /// The pickup's spawn.
    #[error(transparent)]
    Spawn(#[from] crate::world::spawns::SpawnError),
}

/// Drops the stack `request` asks for; the pickup's entity.
pub(crate) fn drop_items(loader: &'static Loader, request: &DropRequest) -> Result<u32, DropError> {
    crate::engine::world::server()?;
    // A drop on a server no phase started the read for starts it itself.
    start(loader);
    let layout = READING.layout().ok_or(DropError::Unread)?;
    let bytes = pickup(layout, request).ok_or(DropError::BadRequest)?;
    crate::inventory::transactions::item_info(loader, request.item.get())?;
    let spawn = enshwick_abi::headed!(SpawnRequest {
        template: enshwick_core::content::Guid(layout.template),
        position: request.position,
        orientation: [0.0, 0.0, 0.0, 1.0],
        level: 0,
        lifetime_ns: 0,
        flags: 0,
    });
    Ok(crate::world::spawns::spawn_with(
        loader,
        &spawn,
        vec![(layout.hash, bytes)],
        0,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAYOUT: Layout = Layout {
        template: [1; 16],
        hash: 7,
        size: 28,
        item: 0,
        level: 20,
        narrow_level: false,
        rarity: 24,
        amount: 26,
    };

    fn request(count: u32, rarity: u32) -> DropRequest {
        enshwick_abi::headed!(DropRequest {
            item: enshwick_core::ItemId::new(0x2a),
            count,
            position: [0.0; 3],
            level: 9,
            rarity,
        })
    }

    #[test]
    fn a_pickup_holds_the_item_level_rarity_and_count_where_the_game_reads_them() {
        let bytes = pickup(&LAYOUT, &request(300, 2)).unwrap();
        assert_eq!(bytes.len(), 28);
        assert_eq!(bytes[0..4], 0x2a_u32.to_le_bytes());
        assert_eq!(bytes[4..20], [0; 16], "no item reference");
        assert_eq!(bytes[20..24], 9_u32.to_le_bytes());
        assert_eq!(bytes[24], 2);
        assert_eq!(bytes[26..28], 300_u16.to_le_bytes());
    }

    const RUNTIME_LAYOUT: Layout = Layout {
        template: [1; 16],
        hash: 8,
        size: 8,
        item: 0,
        level: 4,
        narrow_level: true,
        rarity: 5,
        amount: 6,
    };

    #[test]
    fn a_runtime_pickup_holds_the_nested_data_in_eight_bytes() {
        let bytes = pickup(&RUNTIME_LAYOUT, &request(300, 2)).unwrap();
        assert_eq!(bytes, [0x2a, 0, 0, 0, 9, 2, 0x2c, 1]);
    }

    /// On the server `ENSH_SERVER_EXE` names, the pickup's fields read from
    /// its reflection; a build with the dynamic pickup holds them in eight bytes.
    #[test]
    fn the_pickup_layout_reads_from_the_server_reflection() {
        let Some(path) = std::env::var_os("ENSH_SERVER_EXE") else {
            return;
        };
        let bytes = std::fs::read(path).unwrap();
        let image = enshwick_gamedata::reflect::Image::parse(
            &bytes,
            enshwick_gamedata::reflect::Layout::File,
            None,
        )
        .unwrap();
        let reflection = enshwick_gamedata::reflect::Reflection::scan(&image);
        let (info, layout) = reflected(&reflection).unwrap();
        if info.name() == RUNTIME_PICKUP {
            assert_eq!(
                (
                    layout.size,
                    layout.item,
                    layout.level,
                    layout.rarity,
                    layout.amount
                ),
                (8, 0, 4, 5, 6)
            );
            assert!(layout.narrow_level);
        }
    }

    #[test]
    fn a_level_must_fit_the_builds_level_field() {
        let mut req = request(1, 0);
        req.level = 255;
        assert_eq!(pickup(&RUNTIME_LAYOUT, &req).unwrap()[4], 255);
        req.level = 256;
        assert!(pickup(&RUNTIME_LAYOUT, &req).is_none());
        assert_eq!(
            pickup(&LAYOUT, &req).unwrap()[20..24],
            256_u32.to_le_bytes()
        );
        req.level = u32::MAX;
        assert!(pickup(&RUNTIME_LAYOUT, &req).is_none());
        assert_eq!(
            pickup(&LAYOUT, &req).unwrap()[20..24],
            u32::MAX.to_le_bytes()
        );
    }

    #[test]
    fn malformed_pickup_layouts_are_refused() {
        for layout in [
            Layout {
                size: 7,
                ..RUNTIME_LAYOUT
            },
            Layout {
                level: 5,
                ..RUNTIME_LAYOUT
            },
            Layout {
                amount: usize::MAX,
                ..RUNTIME_LAYOUT
            },
            Layout {
                narrow_level: false,
                ..RUNTIME_LAYOUT
            },
        ] {
            assert!(!layout.valid());
            assert!(pickup(&layout, &request(1, 0)).is_none());
        }
    }

    #[test]
    fn a_runtime_pickup_refuses_unrepresentable_amounts_and_rarities() {
        assert!(pickup(&RUNTIME_LAYOUT, &request(0, 0)).is_none());
        assert!(pickup(&RUNTIME_LAYOUT, &request(65_536, 0)).is_none());
        assert!(pickup(&RUNTIME_LAYOUT, &request(1, 200)).is_none());
        assert_eq!(
            pickup(&RUNTIME_LAYOUT, &request(65_535, 0)).unwrap()[6..8],
            [255, 255]
        );
    }

    #[test]
    fn a_drop_keeps_why_its_item_did_not_read() {
        use crate::content::item_info::ItemInfoError;
        let all = [
            ItemInfoError::Unread,
            ItemInfoError::NoRegistry,
            ItemInfoError::NoWorld,
            ItemInfoError::NoItem,
        ];
        for why in all {
            assert!(
                matches!(DropError::from(why), DropError::Item(kept) if kept == why),
                "{why:?}"
            );
        }
    }

    #[test]
    fn a_drop_without_a_server_world_hands_out_no_entity() {
        let loader: &'static Loader = Box::leak(Box::new(crate::start::tests::bare_loader()));
        assert!(drop_items(loader, &request(5, 0)).is_err());
    }

    /// A reading of its own, which the test's threads share.
    fn reading() -> &'static Reading {
        Box::leak(Box::new(Reading::new()))
    }

    /// Waits for `reading`'s thread to keep what it read.
    fn finished(reading: &Reading) {
        let began = std::time::Instant::now();
        while reading.layout.get().is_none() {
            assert!(began.elapsed().as_secs() < 10, "the read never finished");
            std::thread::yield_now();
        }
    }

    #[test]
    fn the_layout_is_read_once_and_a_failed_read_turns_drops_off_for_good() {
        let reading = reading();
        assert!(reading.layout.get().is_none(), "not started");
        let reads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        for _ in 0..3 {
            let reads = std::sync::Arc::clone(&reads);
            reading.start("build 1", move || {
                reads.fetch_add(1, Ordering::Relaxed);
                Err(ReadLayoutError::Type)
            });
        }
        finished(reading);
        assert_eq!(reads.load(Ordering::Relaxed), 1);
        assert!(reading.layout().is_none());
        let began = std::time::Instant::now();
        let drops = loop {
            let off = crate::engine::diag::parts_off();
            if let Some(drops) = off.into_iter().find(|p| p.part == "item drops") {
                break drops;
            }
            assert!(began.elapsed().as_secs() < 10, "drops never turned off");
            std::thread::yield_now();
        };
        assert!(DROPS_FUSE.is_off());
        // Another test's read in this process may turn the one switch off
        // first, with its own reason.
        let panicked = ReadLayoutError::Panicked.to_string();
        assert!(
            drops.reason.starts_with("its pickup does not read: ") || drops.reason == panicked,
            "listed for the status summary and the Mods screen: {}",
            drops.reason
        );
        reading.start("build 1", || Ok(LAYOUT));
        assert!(reading.layout().is_none(), "no second read");
    }

    #[test]
    fn a_dedicated_server_starts_the_read_as_it_links_and_a_client_does_not() {
        let side = |side| {
            let mut loader = crate::start::tests::bare_loader();
            loader.side = side;
            &*Box::leak(Box::new(loader))
        };
        link(side(Side::CLIENT));
        assert!(
            !READING.started.load(Ordering::Acquire),
            "a client waits to host"
        );
        link(side(Side::SERVER));
        assert!(READING.started.load(Ordering::Acquire));
    }

    #[test]
    fn a_drop_during_the_read_waits_for_it_instead_of_failing() {
        let reading = reading();
        reading.start("build 1", || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            Ok(LAYOUT)
        });
        assert_eq!(reading.layout().map(|l| l.hash), Some(LAYOUT.hash));
    }

    #[test]
    fn a_read_layout_answers_every_drop_and_a_panicking_read_turns_drops_off() {
        let read = reading();
        read.start("build 1", || Ok(LAYOUT));
        finished(read);
        assert_eq!(read.layout().map(|l| l.hash), Some(LAYOUT.hash));
        let panicked = reading();
        panicked.start("build 1", || panic!("a read that panics"));
        finished(panicked);
        assert!(panicked.layout().is_none());
    }

    #[test]
    fn a_read_that_panicked_or_lost_its_thread_is_a_fault_not_the_build() {
        for why in [ReadLayoutError::Panicked, ReadLayoutError::Thread] {
            let fault = Off::fault(DROPS_FUSE.feature(), &why.to_string());
            assert_eq!(format!("{:?}", why.off("build 1")), format!("{fault:?}"));
        }
    }

    #[test]
    fn a_count_of_none_or_past_a_pickup_and_an_unknown_rarity_are_refused() {
        assert!(pickup(&LAYOUT, &request(0, 0)).is_none());
        assert!(pickup(&LAYOUT, &request(65_536, 0)).is_none());
        assert!(pickup(&LAYOUT, &request(65_535, 0)).is_some());
        assert!(pickup(&LAYOUT, &request(1, 200)).is_none());
    }
}
