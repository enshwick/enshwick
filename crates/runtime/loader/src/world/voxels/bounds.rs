//! Bounds of solid, zero-origin worlds in the game's own archive.
//!
//! The root dimensions are in metres (level 5); the live finest grid
//! uses half-metre cells. Match the horizontal dimensions before using
//! the root's height, never the fog or a smaller voxel model's height.

use enshwick_gamedata::archive::Archive;
use enshwick_gamedata::reflect::{Reflection, fnv1a32};

const WORLD: &str = "keen::VoxelWorldResource";
const KIND: &str = "keen::VoxelWorldResourceType";

/// A unique field of the exact reflected type, inside its owner.
fn field(
    reflection: &Reflection<'_>,
    owner: &str,
    name: &str,
    ty: &str,
    width: u32,
) -> Option<usize> {
    let info = reflection.type_info(owner).ok()?;
    let mut fields = info.fields().iter().filter(|f| f.name() == name);
    let (Some(field), None) = (fields.next(), fields.next()) else {
        return None;
    };
    if field.type_name()? != ty
        || reflection.type_info(ty).ok()?.size() != width
        || field.offset().checked_add(u64::from(width))? > u64::from(info.size())
    {
        return None;
    }
    usize::try_from(field.offset()).ok()
}

/// The offsets of all three coordinates of a reflected integer vector.
fn axes(reflection: &Reflection<'_>, ty: &str, scalar: &str) -> Option<[usize; 3]> {
    let offsets = [
        field(reflection, ty, "x", scalar, 4)?,
        field(reflection, ty, "y", scalar, 4)?,
        field(reflection, ty, "z", scalar, 4)?,
    ];
    let mut sorted = offsets;
    sorted.sort_unstable();
    (sorted == [0, 4, 8]).then_some(offsets)
}

/// A readable archive resource, either a candidate root or irrelevant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Root {
    Solid([u32; 3]),
    Ignored,
}

#[derive(Clone, Copy, Debug)]
struct Layout {
    header: usize,
    kind: usize,
    solid: u8,
    size: usize,
    size_axes: [usize; 3],
    origin: usize,
    origin_axes: [usize; 3],
}

impl Layout {
    fn resolve(reflection: &Reflection<'_>) -> Option<Self> {
        let header = usize::try_from(reflection.type_info(WORLD).ok()?.size()).ok()?;
        let kind = field(reflection, WORLD, "type", KIND, 1)?;
        let size = field(reflection, WORLD, "size", "keen::uint3", 12)?;
        let origin = field(reflection, WORLD, "origin", "keen::int3", 12)?;
        let mut spans = [(kind, 1), (size, 12), (origin, 12)];
        spans.sort_unstable();
        if spans.windows(2).any(|s| s[0].0 + s[0].1 > s[1].0) {
            return None;
        }
        Some(Self {
            header,
            kind,
            size,
            origin,
            solid: u8::try_from(reflection.enum_value(KIND, "Solid").ok()?).ok()?,
            size_axes: axes(reflection, "keen::uint3", "keen::uint32")?,
            origin_axes: axes(reflection, "keen::int3", "keen::sint32")?,
        })
    }

    /// The zero-origin solid root's dimensions, or no candidate. A short
    /// resource is an error, not another type of root to ignore.
    fn read(self, bytes: &[u8]) -> Option<Root> {
        if bytes.len() < self.header {
            return None;
        }
        if *bytes.get(self.kind)? != self.solid {
            return Some(Root::Ignored);
        }
        let word = |at: usize| {
            Some(u32::from_le_bytes(
                bytes.get(at..at.checked_add(4)?)?.try_into().ok()?,
            ))
        };
        for axis in self.origin_axes {
            if word(self.origin.checked_add(axis)?)? != 0 {
                return Some(Root::Ignored);
            }
        }
        let [x, y, z] = self.size_axes;
        Some(Root::Solid([
            word(self.size.checked_add(x)?)?,
            word(self.size.checked_add(y)?)?,
            word(self.size.checked_add(z)?)?,
        ]))
    }
}

/// Read the candidate roots off the game thread. An unreadable archive or
/// ambiguous reflected layout cannot justify increasing the height limit.
pub(super) fn roots(archive: &Archive, reflection: &Reflection<'_>) -> Option<Vec<[u32; 3]>> {
    let layout = Layout::resolve(reflection)?;
    let mut roots = Vec::new();
    for key in archive.keys_of(fnv1a32(WORLD.as_bytes())) {
        if let Root::Solid(size) = layout.read(&archive.resource(&key)?)? {
            roots.push(size);
        }
    }
    Some(roots)
}

/// Match exactly one root against the live horizontal grid. Do not select
/// between two roots, even if they happen to have the same height.
pub(super) fn height(roots: &[[u32; 3]], x: u32, z: u32, end: u32) -> Option<u32> {
    let mut matches = roots
        .iter()
        .filter(|s| s[0].checked_mul(2) == Some(x) && s[2].checked_mul(2) == Some(z));
    let (Some(root), None) = (matches.next(), matches.next()) else {
        return None;
    };
    root[1].checked_mul(2).filter(|&y| y > 0 && y <= end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_needs_one_matching_root_and_checked_conversion() {
        let current = [10240, 2508, 10240];
        let old = [10240, 1024, 10240];
        let model = [64, 10, 64];
        assert_eq!(height(&[model, current], 20480, 20480, 1 << 30), Some(5016));
        assert_eq!(height(&[old], 20480, 20480, 1 << 30), Some(2048));
        assert_eq!(height(&[model], 20480, 20480, 1 << 30), None);
        assert_eq!(height(&[old, current], 20480, 20480, 1 << 30), None);
        assert_eq!(height(&[current, current], 20480, 20480, 1 << 30), None);
        assert_eq!(
            height(&[[10240, u32::MAX, 10240]], 20480, 20480, 1 << 30),
            None
        );
        assert_eq!(height(&[[10240, 0, 10240]], 20480, 20480, 1 << 30), None);
        assert_eq!(height(&[current], 20480, 20480, 5000), None);
    }

    #[test]
    fn root_read_refuses_short_bytes_and_ignores_fog_and_nonzero_origin() {
        let layout = Layout {
            header: 28,
            kind: 0,
            solid: 0,
            size: 4,
            size_axes: [0, 4, 8],
            origin: 16,
            origin_axes: [0, 4, 8],
        };
        let mut bytes = [0; 28];
        bytes[4..8].copy_from_slice(&10240u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&2508u32.to_le_bytes());
        bytes[12..16].copy_from_slice(&10240u32.to_le_bytes());
        assert_eq!(layout.read(&bytes), Some(Root::Solid([10240, 2508, 10240])));
        assert_eq!(layout.read(&bytes[..27]), None);
        bytes[0] = 1;
        assert_eq!(layout.read(&bytes), Some(Root::Ignored));
        bytes[0] = 0;
        bytes[20] = 1;
        assert_eq!(layout.read(&bytes), Some(Root::Ignored));
    }
}
