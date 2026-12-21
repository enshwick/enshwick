//! Unwind data for the relays and trampolines, so stack walks and exceptions
//! pass a frame stopped in them.

use windows_sys::Win32::System::Diagnostics::Debug::{
    IMAGE_RUNTIME_FUNCTION_ENTRY, RtlInstallFunctionTableCallback,
};

use super::{BLOCK, CODE, ENTRY, FAR_JUMP, Function, reads};
use crate::engine::unwind_info::{
    CHAIN, CODES, RuntimeFunction, SLOT, TABLE_ENTRY, copies_frame, info_len, parent,
    prologue_code, prologue_offset, slots,
};

/// A hook's moved bytes: `stolen` bytes from `target`, each moved
/// instruction's start offset in the target paired with its start in the
/// trampoline, and where they end in the trampoline; the target offsets of
/// the moved instructions that move the stack pointer other than by a call,
/// and whether one of them is a call.
#[derive(Clone, Copy)]
pub(super) struct Span<'a> {
    pub(super) target: usize,
    pub(super) stolen: usize,
    pub(super) moved: &'a [(usize, usize)],
    pub(super) moved_end: usize,
    pub(super) stack_moves: &'a [usize],
    pub(super) calls: bool,
}

/// Writes the function-table entry and unwind info of an entry at `at`, its
/// offset in the block it sits in, whose relay and trampoline take `length`
/// bytes, into `out`, the entry's bytes after its code. The hook stole
/// `stolen` bytes from `target`.
///
/// Only a hook at its function's start gets the function's codes (see
/// [`copies_frame`]). Any other trampoline gets no entry and unwinds as a
/// leaf, as it did before the hook: one inside its function, one whose
/// moved bytes reach an epilogue, one whose target has no function entry
/// (generated code), and one whose unwind info cannot be read or copied.
/// The warning comes when a moved call makes that leaf lose the frames of a
/// stack walk from below it, or when the info cannot be read: unwind data is
/// an aid, never a reason to leave a hook uninstalled.
pub(super) fn fill(
    at: usize,
    length: usize,
    span: Span<'_>,
    function: Option<Function>,
    out: &mut [u8],
) {
    let Some(function) = function else {
        return;
    };
    if let Err(error) = function_unwind(span, function, out) {
        if matches!(error, UnwindError::Inside) && !span.calls {
            return;
        }
        crate::log!(
            WARN,
            "hook at {:#x}: {}; a stack walk through its trampoline may be wrong",
            span.target,
            error.reason()
        );
        return;
    }
    let rva = |offset: usize| u32::try_from(at + offset).unwrap_or(0);
    let entry = RuntimeFunction {
        begin: rva(0),
        end: rva(length),
        unwind: rva(CODE + TABLE_ENTRY),
    };
    // SAFETY: `RuntimeFunction` is `repr(C)` of three `u32`, so its bytes are
    // `TABLE_ENTRY` initialised bytes, and `out` is the entry's room, at
    // least `TABLE_ENTRY` long since `function_unwind` wrote past it.
    let bytes = unsafe {
        core::slice::from_raw_parts(core::ptr::from_ref(&entry).cast::<u8>(), TABLE_ENTRY)
    };
    out[..TABLE_ENTRY].copy_from_slice(bytes);
}

/// Hands the unwinder the entries of the sealed block at `block`.
pub(super) fn register(block: usize) {
    // SAFETY: `block` is a sealed block that is never freed, and `entry_of`
    // only reads it.
    let added = unsafe {
        RtlInstallFunctionTableCallback(
            block as u64 | 3,
            block as u64,
            u32::try_from(BLOCK).unwrap_or(0),
            Some(entry_of),
            core::ptr::with_exposed_provenance(block),
            core::ptr::null(),
        )
    };
    if added == 0 {
        crate::log!(WARN, "hook trampolines at {block:#x} have no unwind data");
    }
}

/// The function-table entry of the relay and trampoline at `pc` in the block
/// at `block`, for the unwinder; null where none is written.
///
/// The returned pointer is into the sealed block, owned by the loader and
/// never freed, so the unwinder may read it for the life of the process; a
/// null return means the address has no entry. The unwinder calls this on
/// any thread, during exception dispatch and in the crash hook, so it only
/// reads and never panics or allocates.
///
/// # Safety
///
/// - `block` is the context [`register`] gave the unwinder: the base of a
///   sealed block of [`BLOCK`] bytes that is never freed.
/// - `pc` is an address the unwinder is resolving, which may be anything.
unsafe extern "system" fn entry_of(
    pc: u64,
    block: *const core::ffi::c_void,
) -> *mut IMAGE_RUNTIME_FUNCTION_ENTRY {
    let block = block.addr();
    let Some(offset) = usize::try_from(pc)
        .ok()
        .and_then(|pc| pc.checked_sub(block))
        .filter(|&offset| offset < BLOCK)
    else {
        return core::ptr::null_mut();
    };
    let entry = block + offset - offset % ENTRY + CODE;
    // SAFETY: `entry` lies in the sealed, readable block `register` handed
    // the unwinder with this callback, which is never freed or written again.
    let [begin, end, _]: [u32; 3] = unsafe { enshwick_core::raw::read_at(entry as *const u8, 0) };
    if (begin as usize..end as usize).contains(&offset) {
        core::ptr::with_exposed_provenance_mut(entry)
    } else {
        core::ptr::null_mut()
    }
}

/// Writes the unwind info for `function`, whose hook moved the bytes `span`
/// describes, into `out` after the room for its function-table entry; the
/// reason when the trampoline gets none.
///
/// The info holds the codes of the function, its chained entries flattened
/// in, without their epilogue codes or handler: a frame stopped in the relay
/// or the trampoline unwinds as one stopped at the same place in the
/// function's prologue. The prologue length is set to 255, past the whole
/// entry, so the unwinder always treats a trampoline address as inside the
/// prologue (x64 exception handling, "RIP is within the prolog if the
/// distance from the function start to the RIP is less than or equal to the
/// prolog size"; then "the first entry with an offset less than or equal to
/// the offset of the RIP" and those after it apply). Each code's offset is
/// where its instruction has run in the trampoline, and 255, never reached,
/// for one that runs only after the jump back, so a frame on the relay
/// unwinds as the function's entry and one past the moved bytes as past
/// that much of the prologue.
fn function_unwind(span: Span<'_>, function: Function, out: &mut [u8]) -> Result<(), UnwindError> {
    let (header, codes) = out
        .get_mut(TABLE_ENTRY..)
        .ok_or(UnwindError::TooLong)?
        .split_at_mut(CODES);
    let (mut written, mut frame, mut rva) = (0usize, 0u8, function.unwind);
    for depth in 0..CHAIN {
        let at = function
            .image
            .checked_add(rva as usize)
            .filter(|&at| reads(at, CODES))
            .ok_or(UnwindError::Unreadable)?;
        // SAFETY: `reads` checked the four bytes at `at`, in the image the
        // function table names, which stays loaded.
        let head: [u8; 4] = unsafe { enshwick_core::raw::read_at(at as *const u8, 0) };
        let [flags, prolog, count, frame_here] = head;
        if !matches!(flags & 7, 1 | 2) {
            return Err(UnwindError::BadVersion);
        }
        if depth == 0 && !copies_frame(span.target == function.begin, prolog, span.stack_moves) {
            return Err(UnwindError::Inside);
        }
        let len = info_len(head);
        if !reads(at, len) {
            return Err(UnwindError::Unreadable);
        }
        // SAFETY: `reads` checked the `len` bytes at `at`, in the image that
        // stays loaded, and the slice is dropped within the loop.
        let info = unsafe {
            core::slice::from_raw_parts(core::ptr::with_exposed_provenance::<u8>(at), len)
        };
        if frame == 0 {
            frame = frame_here;
        }
        let count = usize::from(count);
        let mut i = 0;
        while i < count {
            let [offset, op] = [info[CODES + i * SLOT], info[CODES + i * SLOT + 1]];
            let taken = slots(op & 0xf, op >> 4).ok_or(UnwindError::UnknownOp)?;
            if i + taken > count {
                return Err(UnwindError::Unreadable);
            }
            if prologue_code(op & 0xf) {
                let room = codes
                    .get_mut(written..written + taken * SLOT)
                    .ok_or(UnwindError::TooLong)?;
                room.copy_from_slice(&info[CODES + i * SLOT..CODES + (i + taken) * SLOT]);
                // A chained entry's codes describe the primary prologue,
                // already run on entry to the trampoline: offset zero.
                room[0] = if depth == 0 {
                    prologue_offset(
                        FAR_JUMP,
                        span.target,
                        span.stolen,
                        span.moved,
                        span.moved_end,
                        function.begin + usize::from(offset),
                    )
                    .ok_or(UnwindError::Misaligned)?
                } else {
                    0
                };
                written += taken * SLOT;
            }
            i += taken;
        }
        let Some(next) = parent(info) else {
            let count = u8::try_from(written / SLOT).map_err(|_| UnwindError::TooLong)?;
            header.copy_from_slice(&[1, u8::MAX, count, frame]);
            return Ok(());
        };
        rva = next;
    }
    Err(UnwindError::ChainTooDeep)
}

/// Why a function's unwind info could not be copied into a trampoline entry.
#[derive(Clone, Copy, Debug)]
enum UnwindError {
    /// The hook is not at its function's start, or its moved bytes reach an
    /// epilogue.
    Inside,
    /// A prologue code ends inside a moved instruction.
    Misaligned,
    /// A page of the info does not read, or the info stops short.
    Unreadable,
    /// The info is not version 1 or 2.
    BadVersion,
    /// An unwind code this does not know.
    UnknownOp,
    /// The prologue has more codes than the entry has room for.
    TooLong,
    /// The chained entries go deeper than the walk follows.
    ChainTooDeep,
}

impl UnwindError {
    fn reason(self) -> &'static str {
        match self {
            Self::Inside => {
                "a call it moved unwinds as a leaf, since only a hook at its function's start, short of any epilogue, carries the function's unwind codes"
            }
            Self::Misaligned => "its unwind codes do not end on its moved instructions",
            Self::Unreadable => "its unwind info does not read",
            Self::BadVersion => "its unwind info is an unknown version",
            Self::UnknownOp => "its unwind info holds an unknown code",
            Self::TooLong => "its prologue has too many unwind codes to copy",
            Self::ChainTooDeep => "its unwind info chains too deep",
        }
    }
}
