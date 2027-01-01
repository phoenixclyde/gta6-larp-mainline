//! What a corrupted mimalloc free-list entry encodes, logged before the abort.
//!
//! mimalloc v3 (3.3.2, `MI_SECURE=4`, `MI_ENCODE_FREELIST=1`) stores each
//! free-list link encoded as `rotl64(p ^ k1, k0 & 63) + k0`, with two random
//! keys per page. When `mi_block_next` decodes a link that lands outside the
//! block's page, it reports `corrupted free list entry of size %zub at %p:
//! value 0x%zx` and, in secure mode, aborts. The printed value does not say
//! whether the stored word (`raw`) differs from a valid encoding by one bit
//! or by many.
//!
//! This module registers `mi_register_output` and `mi_register_error` from
//! `init_mimalloc_tuning` (after the `mi_option_set_default` calls). The
//! output hook forwards every message to stderr unchanged and parses the
//! corrupted entry from it without allocating. The error hook, on `EFAULT`
//! on that thread, reads `raw = *(u64*)block`, finds the `mi_page_t` through
//! mimalloc's two-level `_mi_page_map`, and writes `larp: mi-corrupt:` with
//! the page's keys, `used`/`capacity`, the in-page blocks one bit away from
//! `value`, `raw ^ enc(candidate)` and, when that XOR has one bit, the
//! single-bit position; then `larp: mi-bt-N:` return addresses, then the C
//! runtime's `abort()` (the same terminate as `mi_error_default`). If the
//! output hook saw nothing (e.g. `MIMALLOC_SHOW_ERRORS=0`) it writes
//! `larp: mi-corrupt: no-parse err=EFAULT` and the return addresses, then
//! aborts.
//!
//! Linked symbols, as found in the static mimalloc this binary links
//! (`target/release/build/libmimalloc-sys-1981c1f0d29c8011/out/libmimalloc.a`,
//! the `secure` build: it also holds the `corrupted free list entry` text):
//! - `mi_register_output`, `mi_register_error`: plain `extern "C"` exports
//!   (`include/mimalloc.h:184,187`), present in the archive.
//! - `?_mi_page_map@@3PEAU?$atomic@PEAPEAUmi_page_s@@@std@@EA`: byte-scanned
//!   out of that archive; it is `page-map.c`'s
//!   `_Atomic(mi_submap_t)* _mi_page_map` (the 2-level map, since `MI_SECURE`
//!   is nonzero, `include/mimalloc/bits.h:131`). Note the trailing `EA` (64-bit
//!   data): the shorter name without it is not in the archive.
//!   `u = block >> 16; sub_idx = u & 0x1FFF; idx = u >> 13; page = map[idx][sub_idx]`
//!   (`internal.h:639-654`, `MI_MAX_VABITS = 47` gives 2^18 top entries).
//! - `mi_page_t` field offsets (`include/mimalloc/types.h:382-409`, x64,
//!   `MI_ENCODE_FREELIST`): `used` +0x10, `capacity` +0x12 (both `u16`),
//!   `block_size` +0x28 (`size_t`, 8 bytes), `page_start` +0x30, `keys[0]`
//!   +0x38, `keys[1]` +0x40; total 0x48. Anchored by [`PageLayoutProbe`].

use std::cell::Cell;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

/// mimalloc's corrupt entry line, as `mi_block_next` formats it.
const CORRUPT_MARKER: &[u8] = b"corrupted free list entry of size ";

/// `EFAULT` in the UCRT (`errno.h`).
const EFAULT: c_int = 14;

/// Top-level `_mi_page_map` entries with `MI_MAX_VABITS = 47`:
/// `47 - 13 (sub index) - 16 (64 KiB slice) = 18` bits.
const PAGE_MAP_INDEX_LIMIT: u64 = 1 << 18;
/// Number of `mi_page_t*` entries in one sub map (`1 << 13`).
const PAGE_MAP_SUB_MASK: u64 = (1 << 13) - 1;
/// Shift of one 64 KiB arena slice (`MI_ARENA_SLICE_SHIFT = 13 + 3` on x64).
const SLICE_SHIFT: u32 = 16;

/// The leading fields of `mi_page_t` that this module reads, at their x64
/// offsets from `include/mimalloc/types.h` (`MI_ENCODE_FREELIST` on).
#[repr(C)]
#[derive(Clone, Copy)]
struct PageLayoutProbe {
    _xthread_id: u64,
    _free: u64,
    used: u16,
    capacity: u16,
    _reserved: u16,
    _retire_expire: u8,
    _free_is_zero: u8,
    _local_free: u64,
    _xthread_free: u64,
    block_size: u64,
    page_start: u64,
    keys: [u64; 2],
}

const _: () = {
    assert!(size_of::<PageLayoutProbe>() == 0x48);
    assert!(std::mem::offset_of!(PageLayoutProbe, used) == 0x10);
    assert!(std::mem::offset_of!(PageLayoutProbe, capacity) == 0x12);
    assert!(std::mem::offset_of!(PageLayoutProbe, block_size) == 0x28);
    assert!(std::mem::offset_of!(PageLayoutProbe, page_start) == 0x30);
    assert!(std::mem::offset_of!(PageLayoutProbe, keys) == 0x38);
};

unsafe extern "C" {
    fn mi_register_output(
        out: Option<unsafe extern "C" fn(*const c_char, *mut c_void)>,
        arg: *mut c_void,
    );
    fn mi_register_error(fun: Option<unsafe extern "C" fn(c_int, *mut c_void)>, arg: *mut c_void);
    /// `page-map.c`: `_Atomic(mi_submap_t)* _mi_page_map`, a pointer to the
    /// top-level array of pointers to sub maps of `mi_page_t*`.
    #[link_name = "?_mi_page_map@@3PEAU?$atomic@PEAPEAUmi_page_s@@@std@@EA"]
    static MI_PAGE_MAP: AtomicPtr<*const *const u8>;
    /// The UCRT's abort, which raises SIGABRT and the 0x80000003 int3 the
    /// crash handlers and log signatures expect (unlike `std::process::abort`).
    fn abort() -> !;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn RtlCaptureStackBackTrace(
        frames_to_skip: u32,
        frames_to_capture: u32,
        back_trace: *mut *mut c_void,
        back_trace_hash: *mut u32,
    ) -> u16;
}

static INSTALLED: AtomicBool = AtomicBool::new(false);
/// Set when the `EFAULT` handler starts; a second one aborts at once.
static HANDLED: AtomicBool = AtomicBool::new(false);

/// Registers this module's mimalloc output and error hooks, once.
pub(crate) fn install() {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }
    // SAFETY: both callbacks match mimalloc's `mi_output_fun`/`mi_error_fun`
    // signatures, take no allocation, and stay valid for the process lifetime.
    unsafe {
        mi_register_output(Some(on_output), std::ptr::null_mut());
        mi_register_error(Some(on_error), std::ptr::null_mut());
    }
}

/// The corrupted entry parsed from mimalloc's output on this thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct CorruptEntry {
    block: u64,
    size: u64,
    value: u64,
}

/// What the output hook has parsed on this thread so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Armed {
    parsed: bool,
    thread: u64,
    entry: CorruptEntry,
}

impl Armed {
    const NONE: Self = Self {
        parsed: false,
        thread: 0,
        entry: CorruptEntry { block: 0, size: 0, value: 0 },
    };
}

thread_local! {
    static ARMED: Cell<Armed> = const { Cell::new(Armed::NONE) };
}

/// Feeds one output message into `armed`: a thread prefix sets `thread`, a
/// corrupted-entry body sets `entry` and `parsed` (mimalloc sends these as
/// two separate callbacks; either may arrive alone).
fn apply_output(mut armed: Armed, text: &[u8]) -> Armed {
    if let Some(thread) = parse_thread(text) {
        armed.thread = thread;
    }
    if let Some(entry) = parse_corrupt(text) {
        armed.entry = entry;
        armed.parsed = true;
    }
    armed
}

/// Parses the thread address of mimalloc's prefix
/// `mimalloc: error: thread 0x<hex>: `; `None` on the main thread (no prefix
/// thread there).
fn parse_thread(text: &[u8]) -> Option<u64> {
    const MARKER: &[u8] = b"thread 0x";
    let at = find_bytes(text, MARKER)? + MARKER.len();
    let (id, rest) = take_hex(&text[at..])?;
    rest.strip_prefix(b":")?;
    Some(id)
}

/// Parses `corrupted free list entry of size <dec>b at 0x<hex>: value 0x<hex>`.
fn parse_corrupt(text: &[u8]) -> Option<CorruptEntry> {
    let at = find_bytes(text, CORRUPT_MARKER)? + CORRUPT_MARKER.len();
    let (size, rest) = take_dec(&text[at..])?;
    let rest = rest.strip_prefix(b"b at ")?;
    let (block, rest) = take_hex(rest)?;
    let rest = rest.strip_prefix(b": value ")?;
    let (value, _) = take_hex(rest)?;
    Some(CorruptEntry { block, size, value })
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack.windows(needle.len()).position(|window| window == needle)
}

/// Reads a non-empty run of decimal digits as `u64`.
fn take_dec(text: &[u8]) -> Option<(u64, &[u8])> {
    let mut value: u64 = 0;
    let mut i = 0;
    while i < text.len() && text[i].is_ascii_digit() {
        value = value.checked_mul(10)?.checked_add(u64::from(text[i] - b'0'))?;
        i += 1;
    }
    (i > 0).then(|| (value, &text[i..]))
}

/// Reads an optional `0x`/`0X` and a non-empty run of hex digits as `u64`.
fn take_hex(text: &[u8]) -> Option<(u64, &[u8])> {
    let text = text.strip_prefix(b"0x").or_else(|| text.strip_prefix(b"0X")).unwrap_or(text);
    let mut value: u64 = 0;
    let mut i = 0;
    while i < text.len() {
        let digit = match text[i] {
            b'0'..=b'9' => text[i] - b'0',
            b'a'..=b'f' => text[i] - b'a' + 10,
            b'A'..=b'F' => text[i] - b'A' + 10,
            _ => break,
        };
        value = value.checked_mul(16)?.checked_add(u64::from(digit))?;
        i += 1;
    }
    (i > 0).then(|| (value, &text[i..]))
}

/// `mi_ptr_encode`: `rotl64(p ^ k1, k0 & 63) + k0` (`internal.h:1035-1038`).
fn encode_ptr(pointer: u64, keys: [u64; 2]) -> u64 {
    (pointer ^ keys[1]).rotate_left((keys[0] & 63) as u32).wrapping_add(keys[0])
}

/// `mi_ptr_decode`: `rotr64(x - k0, k0 & 63) ^ k1` (`internal.h:1030-1032`).
fn decode_ptr(encoded: u64, keys: [u64; 2]) -> u64 {
    encoded.wrapping_sub(keys[0]).rotate_right((keys[0] & 63) as u32) ^ keys[1]
}

/// The `mi_page_t` fields read from the page map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PageMeta {
    page: u64,
    page_start: u64,
    block_size: u64,
    used: u16,
    capacity: u16,
    keys: [u64; 2],
}

/// Whether `block` is a block start of `page` with the size the message gave.
///
/// `page_start` is not always the 64 KiB slice base: with separated page meta
/// (`MI_PAGE_META_IS_SEPARATED = 1`, always on x64) mimalloc offsets it by
/// `block_size` for small power-of-two block sizes up to 512 bytes so those
/// blocks keep their natural alignment (`arena.c` `mi_arenas_page_alloc_fresh`:
/// `block_start += block_size`). B37's 80-byte blocks start at the slice base;
/// B41's 16-byte blocks at slice + 0x10. The invariant that holds for both is
/// that the block is a `block_size` multiple from `page_start` inside the page.
fn page_matches(page: &PageMeta, block: u64, size: u64) -> bool {
    page.block_size == size
        && page.block_size > 0
        && page.capacity > 0
        && page.used <= page.capacity
        && page.keys[0] != 0
        && page.keys[1] != 0
        && in_page(block, page)
}

/// Whether `candidate` is a block start inside the page.
fn in_page(candidate: u64, page: &PageMeta) -> bool {
    let Some(len) = page.block_size.checked_mul(u64::from(page.capacity)) else {
        return false;
    };
    let Some(offset) = candidate.checked_sub(page.page_start) else {
        return false;
    };
    page.block_size > 0 && offset < len && offset % page.block_size == 0
}

/// In-page candidates `value ^ (1 << bit)` and the XOR of `raw` with each
/// candidate's clean encoding; `raw_xor` with one bit set means the stored
/// encoded word differs from that valid encoding by that single bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CandidateScan {
    bits: [u8; 64],
    len: usize,
    /// Preferred candidate's `raw ^ enc(candidate)`: the first with a single
    /// bit set, else the first candidate, else 0.
    raw_xor: u64,
    /// The single bit of `raw_xor` when it has one, else `None`.
    single_bit: Option<u8>,
}

impl CandidateScan {
    const fn empty() -> Self {
        Self { bits: [0; 64], len: 0, raw_xor: 0, single_bit: None }
    }
}

fn scan_candidates(value: u64, raw: u64, page: &PageMeta) -> CandidateScan {
    let mut scan = CandidateScan::empty();
    let mut found = false;
    let mut found_single = false;
    for bit in 0..64u8 {
        let candidate = value ^ (1u64 << bit);
        if !in_page(candidate, page) {
            continue;
        }
        let raw_xor = raw ^ encode_ptr(candidate, page.keys);
        let single = (raw_xor.count_ones() == 1).then(|| raw_xor.trailing_zeros() as u8);
        if let Some(slot) = scan.bits.get_mut(scan.len) {
            *slot = bit;
            scan.len += 1;
        }
        if !found || (single.is_some() && !found_single) {
            found = true;
            found_single = single.is_some();
            scan.raw_xor = raw_xor;
            scan.single_bit = single;
        }
    }
    scan
}

/// Everything one `larp: mi-corrupt:` line states.
#[derive(Clone, Copy, Debug)]
struct CorruptReport {
    thread: u64,
    entry: CorruptEntry,
    raw: Option<u64>,
    page: Option<PageMeta>,
    scan: CandidateScan,
    /// Whether the page's keys decode `raw` back to the message's `value`.
    dec_ok: bool,
}

/// Builds the report for an armed entry; reads memory only after
/// `VirtualQuery` says it is committed and accessible.
fn build_report(armed: Armed) -> CorruptReport {
    let entry = armed.entry;
    let mut report = CorruptReport {
        thread: armed.thread,
        entry,
        raw: None,
        page: None,
        scan: CandidateScan::empty(),
        dec_ok: false,
    };
    let Some(raw) = read_u64(entry.block) else {
        return report;
    };
    report.raw = Some(raw);
    let Some(page) = page_meta(entry.block) else {
        return report;
    };
    if !page_matches(&page, entry.block, entry.size) {
        return report;
    }
    report.dec_ok = decode_ptr(raw, page.keys) == entry.value;
    report.scan = scan_candidates(entry.value, raw, &page);
    report.page = Some(page);
    report
}

/// Looks `block`'s page up in mimalloc's two-level `_mi_page_map`.
fn page_meta(block: u64) -> Option<PageMeta> {
    // SAFETY: `MI_PAGE_MAP` is a data symbol in the linked mimalloc archive;
    // the load reads that one pointer, as `_mi_page_map_at` does (relaxed).
    let map = unsafe { MI_PAGE_MAP.load(Ordering::Relaxed) } as usize as u64;
    if map == 0 {
        return None;
    }
    let u = block >> SLICE_SHIFT;
    let idx = u >> 13;
    let sub_idx = u & PAGE_MAP_SUB_MASK;
    if idx >= PAGE_MAP_INDEX_LIMIT {
        return None;
    }
    let sub = read_u64(map.wrapping_add(idx * 8))?;
    if sub == 0 {
        return None;
    }
    let page = read_u64(sub.wrapping_add(sub_idx * 8))?;
    if page == 0 || !readable(page, size_of::<PageLayoutProbe>()) {
        return None;
    }
    // SAFETY: `readable` checked the whole probe is committed and accessible;
    // `ptr::read` copies plain integers without forming a reference.
    let probe = unsafe { (page as *const PageLayoutProbe).read() };
    Some(PageMeta {
        page,
        page_start: probe.page_start,
        block_size: probe.block_size,
        used: probe.used,
        capacity: probe.capacity,
        keys: probe.keys,
    })
}

/// Reads a `u64` at `address` when every page it spans is committed and
/// accessible (mimalloc's structures came from corrupted state).
fn read_u64(address: u64) -> Option<u64> {
    if !readable(address, 8) {
        return None;
    }
    // SAFETY: `readable` checked the 8 bytes are committed and accessible, and
    // a `u64` has no invalid bit patterns.
    Some(unsafe { (address as *const u64).read() })
}

/// Whether `[address, address + len)` is in committed, accessible memory
/// (`VirtualQuery`: `MEM_COMMIT`, neither `PAGE_NOACCESS` nor `PAGE_GUARD`).
fn readable(address: u64, len: usize) -> bool {
    use windows_sys::Win32::System::Memory::{
        MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_GUARD, PAGE_NOACCESS, VirtualQuery,
    };
    if address == 0 {
        return false;
    }
    let Some(end) = address.checked_add(len as u64) else {
        return false;
    };
    let mut at = address;
    while at < end {
        // SAFETY: plain POD filled in by the query.
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a valid out pointer of the right size; asks about one address.
        let got = unsafe { VirtualQuery(at as *const c_void, &mut info, size_of_val(&info)) };
        if got == 0 || info.State != MEM_COMMIT || (info.Protect & (PAGE_NOACCESS | PAGE_GUARD)) != 0
        {
            return false;
        }
        let Some(region_end) = (info.BaseAddress as usize as u64).checked_add(info.RegionSize as u64)
        else {
            return false;
        };
        if region_end <= at {
            return false;
        }
        at = region_end;
    }
    true
}

/// Fixed-size stack text buffer; no allocation, no panic on overflow (text
/// past the end is dropped).
struct StackBuf<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> StackBuf<N> {
    const fn new() -> Self {
        Self { bytes: [0; N], len: 0 }
    }

    fn push(&mut self, byte: u8) {
        if let Some(slot) = self.bytes.get_mut(self.len) {
            *slot = byte;
            self.len += 1;
        }
    }

    fn push_bytes(&mut self, text: &[u8]) {
        for &byte in text {
            self.push(byte);
        }
    }

    /// Decimal, no padding: `0`, `35`.
    fn push_dec(&mut self, mut value: u64) {
        let mut digits = [0u8; 20];
        let mut count = 0;
        loop {
            digits[count] = b'0' + (value % 10) as u8;
            count += 1;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        while count > 0 {
            count -= 1;
            self.push(digits[count]);
        }
    }

    /// `0x` and lowercase hex, no padding: `0x0`, `0x800000000`.
    fn push_hex(&mut self, value: u64) {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        self.push_bytes(b"0x");
        let mut started = false;
        for shift in (0..16).rev() {
            let digit = ((value >> (shift * 4)) & 0xF) as usize;
            if digit != 0 || started || shift == 0 {
                started = true;
                self.push(DIGITS[digit]);
            }
        }
    }

    fn as_bytes(&self) -> &[u8] {
        self.bytes.get(..self.len).unwrap_or(&[])
    }
}

/// Writes the `larp: mi-corrupt:` line for `report`.
fn format_report<const N: usize>(buf: &mut StackBuf<N>, report: &CorruptReport) {
    buf.push_bytes(b"larp: mi-corrupt: thread=");
    buf.push_hex(report.thread);
    buf.push_bytes(b" size=");
    buf.push_dec(report.entry.size);
    buf.push_bytes(b" block=");
    buf.push_hex(report.entry.block);
    buf.push_bytes(b" value=");
    buf.push_hex(report.entry.value);
    buf.push_bytes(b" raw=");
    buf.push_hex(report.raw.unwrap_or(0));
    let Some(page) = &report.page else {
        buf.push_bytes(b" page_ok=0\n");
        return;
    };
    buf.push_bytes(b" page=");
    buf.push_hex(page.page);
    buf.push_bytes(b" keys=");
    buf.push_hex(page.keys[0]);
    buf.push(b',');
    buf.push_hex(page.keys[1]);
    buf.push_bytes(b" page_start=");
    buf.push_hex(page.page_start);
    buf.push_bytes(b" used=");
    buf.push_dec(u64::from(page.used));
    buf.push_bytes(b" cap=");
    buf.push_dec(u64::from(page.capacity));
    buf.push_bytes(b" cand=");
    let bits = report.scan.bits.get(..report.scan.len.min(64)).unwrap_or(&[]);
    if bits.is_empty() {
        buf.push_bytes(b"none");
    }
    for (index, &bit) in bits.iter().enumerate() {
        if index > 0 {
            buf.push(b',');
        }
        buf.push_bytes(b"bit");
        buf.push_dec(u64::from(bit));
    }
    buf.push_bytes(b" raw_xor=");
    buf.push_hex(report.scan.raw_xor);
    buf.push_bytes(b" single_bit=");
    match report.scan.single_bit {
        Some(bit) => buf.push_dec(u64::from(bit)),
        None => buf.push_bytes(b"none"),
    }
    buf.push_bytes(b" dec_ok=");
    buf.push(if report.dec_ok { b'1' } else { b'0' });
    buf.push_bytes(b" page_ok=1\n");
}

const NO_PARSE_LINE: &[u8] = b"larp: mi-corrupt: no-parse err=EFAULT\n";

fn format_no_parse<const N: usize>(buf: &mut StackBuf<N>) {
    buf.push_bytes(NO_PARSE_LINE);
}

/// Writes `text` to the process's standard error handle as is.
fn write_stderr(mut text: &[u8]) {
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::Storage::FileSystem::WriteFile;
    use windows_sys::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE};
    // SAFETY: reads the process's standard handle; no pointer arguments.
    let handle = unsafe { GetStdHandle(STD_ERROR_HANDLE) };
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return;
    }
    while !text.is_empty() {
        let chunk = text.len().min(u32::MAX as usize);
        let mut written: u32 = 0;
        // SAFETY: `text` is readable for `chunk` bytes; `written` is a valid out word.
        let ok = unsafe {
            WriteFile(handle, text.as_ptr(), chunk as u32, &mut written, std::ptr::null_mut())
        };
        let done = (written as usize).min(text.len());
        if ok == 0 || done == 0 {
            return;
        }
        text = &text[done..];
    }
}

/// Writes the caller's return addresses as `larp: mi-bt-N:` lines.
fn log_backtrace() {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    const FRAMES: usize = 24;
    let mut frames = [std::ptr::null_mut::<c_void>(); FRAMES];
    // SAFETY: captures at most `FRAMES` return addresses into `frames`.
    let count =
        unsafe { RtlCaptureStackBackTrace(0, FRAMES as u32, frames.as_mut_ptr(), std::ptr::null_mut()) }
            as usize;
    let count = count.min(FRAMES);
    // SAFETY: a null name asks for this process's main module handle.
    let main = unsafe { GetModuleHandleW(std::ptr::null()) } as usize as u64;
    let main_size = image_size(main);
    for (index, &frame) in frames.get(..count).unwrap_or(&[]).iter().enumerate() {
        let address = frame as usize as u64;
        let mut buf = StackBuf::<96>::new();
        buf.push_bytes(b"larp: mi-bt-");
        buf.push_dec(index as u64);
        buf.push_bytes(b": ");
        if main != 0 && address >= main && address < main.saturating_add(main_size) {
            buf.push_bytes(b"larp.exe+");
            buf.push_hex(address - main);
        } else {
            buf.push_bytes(b"addr=");
            buf.push_hex(address);
        }
        buf.push(b'\n');
        write_stderr(buf.as_bytes());
    }
}

/// The main module's `SizeOfImage` from its mapped PE headers, or 0.
fn image_size(base: u64) -> u64 {
    if base == 0 || !readable(base + 0x3c, 4) {
        return 0;
    }
    // SAFETY: `readable` checked the DOS header's `e_lfanew` word is accessible.
    let lfanew = unsafe { ((base + 0x3c) as *const u32).read() } as u64;
    if !readable(base.wrapping_add(lfanew).wrapping_add(0x50), 4) {
        return 0;
    }
    // SAFETY: the PE optional header's `SizeOfImage` (e_lfanew + 0x18 + 0x38)
    // is accessible per the check above.
    u64::from(unsafe { ((base + lfanew + 0x50) as *const u32).read() })
}

/// mimalloc's output hook: forwards the message to stderr and, without
/// allocating, records the thread prefix and a corrupted entry.
unsafe extern "C" fn on_output(msg: *const c_char, _arg: *mut c_void) {
    if msg.is_null() {
        return;
    }
    // SAFETY: mimalloc passes a NUL-terminated message valid for this call.
    let text = unsafe { CStr::from_ptr(msg) }.to_bytes();
    write_stderr(text);
    let _ = ARMED.try_with(|armed| {
        armed.set(apply_output(armed.get(), text));
    });
}

/// mimalloc's error hook: on `EFAULT`, reports what the corrupted link
/// holds and aborts; any other error returns as `mi_error_default` does.
unsafe extern "C" fn on_error(err: c_int, _arg: *mut c_void) {
    if err != EFAULT {
        return;
    }
    if HANDLED.swap(true, Ordering::AcqRel) {
        // SAFETY: a later fatal error while already reporting; terminate as
        // mimalloc would have without a handler.
        unsafe { abort() }
    }
    let armed = ARMED.try_with(Cell::get).unwrap_or(Armed::NONE);
    if armed.parsed {
        let report = build_report(armed);
        let mut buf = StackBuf::<1024>::new();
        format_report(&mut buf, &report);
        write_stderr(buf.as_bytes());
    } else {
        let mut buf = StackBuf::<64>::new();
        format_no_parse(&mut buf);
        write_stderr(buf.as_bytes());
    }
    log_backtrace();
    // SAFETY: the UCRT's abort terminates the process as `mi_error_default` does.
    unsafe { abort() }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use super::{
        Armed, CandidateScan, CorruptEntry, CorruptReport, MI_PAGE_MAP, NO_PARSE_LINE, PageMeta,
        StackBuf, apply_output, decode_ptr, encode_ptr, format_no_parse, format_report, in_page,
        page_matches, parse_corrupt, parse_thread, scan_candidates,
    };

    const B41_PREFIX: &[u8] = b"mimalloc: error: thread 0x800033B000: ";
    const B41_BODY: &[u8] =
        b"corrupted free list entry of size 16b at 0x008026440980: value 0x80244448A0\n";
    const B37_PREFIX: &[u8] = b"mimalloc: error: thread 0x8000342000: ";
    const B37_BODY: &[u8] =
        b"corrupted free list entry of size 80b at 0x008037C5F500: value 0xC000008037C56630\n";
    const B38_BODY: &[u8] =
        b"corrupted free list entry of size 640b at 0x008136FF1B80: value 0xF08136FF5000\n";

    #[test]
    fn parses_the_b41_corrupted_free_list_message() {
        assert_eq!(
            parse_corrupt(B41_BODY),
            Some(CorruptEntry { block: 0x008026440980, size: 16, value: 0x80244448A0 })
        );
    }

    #[test]
    fn parses_the_b37_and_b38_messages_and_ignores_other_text() {
        assert_eq!(
            parse_corrupt(B37_BODY),
            Some(CorruptEntry { block: 0x008037C5F500, size: 80, value: 0xC000008037C56630 })
        );
        assert_eq!(
            parse_corrupt(B38_BODY),
            Some(CorruptEntry { block: 0x008136FF1B80, size: 640, value: 0xF08136FF5000 })
        );
        // Lowercase hex without the trailing newline.
        assert_eq!(
            parse_corrupt(b"corrupted free list entry of size 16b at 0x100: value 0x2"),
            Some(CorruptEntry { block: 0x100, size: 16, value: 2 })
        );
        // Prefix alone, decoys and truncated text carry no entry.
        for other in [
            B41_PREFIX,
            b"mimalloc: error: corrupted free list entry of size 16b at 0x100\n",
            b"corrupted free list entry of size 16b at 0x100: value 0x\n",
            b"corrupted free list entry of size b at 0x100: value 0x2\n",
            b"corrupted free list entry of size 16b at 0x: value 0x2\n",
            b"",
        ] {
            assert_eq!(parse_corrupt(other), None, "{other:?}");
        }
    }

    #[test]
    fn splits_the_thread_prefix_and_body_across_two_callbacks() {
        let after_prefix = apply_output(Armed::NONE, B41_PREFIX);
        assert_eq!(parse_thread(B41_PREFIX), Some(0x800033B000));
        assert!(!after_prefix.parsed, "the prefix alone arms nothing");
        assert_eq!(after_prefix.thread, 0x800033B000);

        let after_body = apply_output(after_prefix, B41_BODY);
        assert!(after_body.parsed);
        assert_eq!(after_body.thread, 0x800033B000);
        assert_eq!(
            after_body.entry,
            CorruptEntry { block: 0x008026440980, size: 16, value: 0x80244448A0 }
        );
        // A body without a prefix (main thread) still arms the entry.
        let main_thread = apply_output(Armed::NONE, B41_BODY);
        assert!(main_thread.parsed);
        assert_eq!(main_thread.thread, 0);
        // The B37 prefix is the same shape; the main thread's has no thread id.
        assert_eq!(parse_thread(B37_PREFIX), Some(0x8000342000));
        assert_eq!(parse_thread(b"mimalloc: error: "), None);
    }

    #[test]
    fn no_parse_branch_holds_when_no_corrupt_line_arrived() {
        // With MIMALLOC_SHOW_ERRORS=0 the output hook never sees the entry.
        let quiet = apply_output(Armed::NONE, b"mimalloc: warning: something else\n");
        assert!(!quiet.parsed);
        let mut buf = StackBuf::<64>::new();
        format_no_parse(&mut buf);
        assert_eq!(buf.as_bytes(), NO_PARSE_LINE);
        assert_eq!(NO_PARSE_LINE, b"larp: mi-corrupt: no-parse err=EFAULT\n");
    }

    #[test]
    fn encodes_and_decodes_like_mimalloc() {
        // Worked out by hand from `rotl64(p ^ k1, k0) + k0`:
        // k0=1, k1=2, p=0x1000 -> rotl(0x1002, 1) + 1 = 0x2004 + 1.
        assert_eq!(encode_ptr(0x1000, [1, 2]), 0x2005);
        assert_eq!(decode_ptr(0x2005, [1, 2]), 0x1000);
        // k0=0x3F: rotate by 63 then add 0x3F; a bit 63 rotation wraps to bit 62.
        assert_eq!(encode_ptr(1, [0x3F, 0]), 0x8000_0000_0000_003F);
        assert_eq!(decode_ptr(0x8000_0000_0000_003F, [0x3F, 0]), 1);
        // Round trip over assorted keys and pointers, including the B37/B41 shapes.
        let pointers = [
            0u64,
            1,
            0x0080_37C5_6630,
            0x8037_C56630,
            0x0081_36FF_5000,
            0xFFFF_FFFF_FFFF_FFF0,
            0x8000_0000_0000_0000,
        ];
        let keys = [
            [0x91b7_584a_2265_b1f5, 0xcd61_3e30_d8f1_6adf],
            [1, 2],
            [0xFFFF_FFFF_FFFF_FFFF, 0x8000_0000_0000_0001],
            [0x3F, 0x1234_5678_9abc_def0],
        ];
        for k in keys {
            for p in pointers {
                assert_eq!(decode_ptr(encode_ptr(p, k), k), p, "p={p:#x} k={k:?}");
            }
        }
    }

    // A synthetic page and keys where flipping bit 35 of the stored encoded
    // word of block 0x8037c52040 yields the log's value 0x408037c52040, whose
    // single-bit neighbour at bit 46 is that block (the B37 shape).
    const K0: u64 = 0x91b7_584a_2265_b1f5;
    const K1: u64 = 0xcd61_3e30_d8f1_6adf;
    const PAGE_START: u64 = 0x8037_C50000;
    const PAGE_SIZE: u64 = 16;
    const PAGE_CAP: u16 = 4096;
    const CLEAN_BLOCK: u64 = 0x8037_C52040;
    const RAW_SINGLE: u64 = 0xe5b1_0479_f883_987e;
    const VALUE_SINGLE: u64 = 0x4080_37c5_2040;

    fn synthetic_page() -> PageMeta {
        PageMeta {
            page: 0x8001_38b7_a0,
            page_start: PAGE_START,
            block_size: PAGE_SIZE,
            used: 5,
            capacity: PAGE_CAP,
            keys: [K0, K1],
        }
    }

    #[test]
    fn finds_the_single_bit_flip_of_the_encoded_word() {
        let page = synthetic_page();
        assert_eq!(decode_ptr(RAW_SINGLE, [K0, K1]), VALUE_SINGLE);
        assert_eq!(encode_ptr(CLEAN_BLOCK, [K0, K1]), RAW_SINGLE ^ (1 << 35));

        let scan = scan_candidates(VALUE_SINGLE, RAW_SINGLE, &page);
        assert_eq!(scan.len, 1, "{scan:?}");
        assert_eq!(&scan.bits[..scan.len], &[46]);
        assert_eq!(VALUE_SINGLE ^ (1 << 46), CLEAN_BLOCK);
        assert_eq!(scan.raw_xor, 0x8_0000_0000, "bit 35 of the stored encoded word");
        assert_eq!(scan.single_bit, Some(35));
    }

    #[test]
    fn rejects_candidates_outside_the_page_or_unaligned() {
        let page = synthetic_page();
        assert!(in_page(PAGE_START, &page));
        assert!(in_page(PAGE_START + PAGE_SIZE * (PAGE_CAP as u64 - 1), &page));
        assert!(!in_page(PAGE_START + 8, &page), "not a block start");
        assert!(!in_page(PAGE_START + PAGE_SIZE * (PAGE_CAP as u64), &page), "past the page");
        assert!(!in_page(PAGE_START - PAGE_SIZE, &page), "before the page");
        // Bit 16 of page_start - 1 clears the slice base and leaves the low
        // bits set (unaligned); no other single-bit neighbour is in the page.
        let scan = scan_candidates(PAGE_START - 1, 0, &page);
        assert_eq!(scan.len, 0, "{scan:?}");
        // A value past the page end whose set bits are far above the page.
        let far = (PAGE_START + PAGE_SIZE * (PAGE_CAP as u64 + 5)) | (1 << 62);
        let scan = scan_candidates(far, 0, &page);
        assert_eq!(scan.len, 0, "{scan:?}");
    }

    #[test]
    fn multi_bit_corruption_is_not_reported_as_single_bit() {
        let page = synthetic_page();
        let two_bits = (1u64 << 35) | (1u64 << 36);
        // Same value, so the same in-page candidate bit 46, but the stored
        // word now differs from its encoding in two bits.
        let scan = scan_candidates(VALUE_SINGLE, encode_ptr(CLEAN_BLOCK, [K0, K1]) ^ two_bits, &page);
        assert_eq!(scan.len, 1, "{scan:?}");
        assert_eq!(&scan.bits[..scan.len], &[46]);
        assert_eq!(scan.raw_xor, two_bits);
        assert_eq!(scan.single_bit, None);
        // A corrupted word whose decoded value is not one bit from any block
        // finds no candidate at all and keeps the self-check false.
        let raw_two = encode_ptr(CLEAN_BLOCK, [K0, K1]) ^ two_bits;
        let decoded = decode_ptr(raw_two, [K0, K1]);
        let scan = scan_candidates(decoded, raw_two, &page);
        assert_eq!(scan.len, 0, "{scan:?}");
        assert_eq!(scan, CandidateScan::empty());
    }

    #[test]
    fn validates_page_fields_against_block_and_size() {
        let page = synthetic_page();
        let block = PAGE_START + 16 * 0x25;
        assert!(page_matches(&page, block, PAGE_SIZE));
        assert!(page_matches(&page, PAGE_START, PAGE_SIZE));
        assert!(!page_matches(&page, block, 32), "block_size must equal the logged size");
        assert!(!page_matches(&page, PAGE_START + 8, PAGE_SIZE), "not a block start");
        assert!(
            !page_matches(&page, PAGE_START + PAGE_SIZE * (PAGE_CAP as u64), PAGE_SIZE),
            "past the page"
        );
        assert!(!page_matches(&page, PAGE_START - PAGE_SIZE, PAGE_SIZE), "before the page");
        let mut bad = page;
        bad.keys = [0, K1];
        assert!(!page_matches(&bad, block, PAGE_SIZE), "zero key");
        let mut bad = page;
        bad.keys = [K0, 0];
        assert!(!page_matches(&bad, block, PAGE_SIZE), "zero key");
        let mut bad = page;
        bad.used = PAGE_CAP + 1;
        assert!(!page_matches(&bad, block, PAGE_SIZE), "used above capacity");
        let mut bad = page;
        bad.block_size = 0;
        assert!(!page_matches(&bad, block, 0), "zero block size");
        // B41's 16-byte blocks have page_start at slice + 0x10, not the slice base.
        let b41 = PageMeta {
            page: 0x8001_f00010,
            page_start: 0x8026_440010,
            block_size: 16,
            used: 9,
            capacity: 4096,
            keys: [K0, K1],
        };
        assert!(page_matches(&b41, 0x8026_440980, 16));
        assert!(!page_matches(&b41, 0x8026_440000, 16), "before page_start");
    }

    #[test]
    fn formats_the_corrupt_line_with_page_fields() {
        let report = CorruptReport {
            thread: 0xb41,
            entry: CorruptEntry { block: 0x0080_2644_0980, size: 16, value: VALUE_SINGLE },
            raw: Some(RAW_SINGLE),
            page: Some(synthetic_page()),
            scan: scan_candidates(VALUE_SINGLE, RAW_SINGLE, &synthetic_page()),
            dec_ok: decode_ptr(RAW_SINGLE, [K0, K1]) == VALUE_SINGLE,
        };
        let mut buf = StackBuf::<1024>::new();
        format_report(&mut buf, &report);
        assert_eq!(
            std::str::from_utf8(buf.as_bytes()).unwrap(),
            "larp: mi-corrupt: thread=0xb41 size=16 block=0x8026440980 value=0x408037c52040 \
             raw=0xe5b10479f883987e page=0x800138b7a0 \
             keys=0x91b7584a2265b1f5,0xcd613e30d8f16adf page_start=0x8037c50000 used=5 cap=4096 \
             cand=bit46 raw_xor=0x800000000 single_bit=35 dec_ok=1 page_ok=1\n"
        );
    }

    #[test]
    fn formats_page_ok_zero_line_with_raw_and_values() {
        let report = CorruptReport {
            thread: 0,
            entry: CorruptEntry { block: 0x0080_2644_0980, size: 16, value: 0x8024_4448_a0 },
            raw: Some(0x1234),
            page: None,
            scan: CandidateScan::empty(),
            dec_ok: false,
        };
        let mut buf = StackBuf::<1024>::new();
        format_report(&mut buf, &report);
        assert_eq!(
            std::str::from_utf8(buf.as_bytes()).unwrap(),
            "larp: mi-corrupt: thread=0x0 size=16 block=0x8026440980 value=0x80244448a0 raw=0x1234 page_ok=0\n"
        );
        // No readable raw word: the line still carries thread/size/block/value.
        let report = CorruptReport { raw: None, ..report };
        let mut buf = StackBuf::<1024>::new();
        format_report(&mut buf, &report);
        assert_eq!(
            std::str::from_utf8(buf.as_bytes()).unwrap(),
            "larp: mi-corrupt: thread=0x0 size=16 block=0x8026440980 value=0x80244448a0 raw=0x0 page_ok=0\n"
        );
    }

    #[test]
    fn stack_buffer_formats_decimal_and_hex_without_padding() {
        let mut buf = StackBuf::<64>::new();
        buf.push_dec(0);
        buf.push(b' ');
        buf.push_dec(35);
        buf.push(b' ');
        buf.push_dec(u64::MAX);
        buf.push(b' ');
        buf.push_hex(0);
        buf.push(b' ');
        buf.push_hex(35);
        buf.push(b' ');
        buf.push_hex(u64::MAX);
        assert_eq!(
            std::str::from_utf8(buf.as_bytes()).unwrap(),
            "0 35 18446744073709551615 0x0 0x23 0xffffffffffffffff"
        );
        // Text past the fixed capacity is dropped, not panicked on.
        let mut tiny = StackBuf::<4>::new();
        tiny.push_bytes(b"abcdef");
        assert_eq!(tiny.as_bytes(), b"abcd");
    }

    #[test]
    fn page_map_lookup_finds_a_real_allocated_block() {
        // Touching the allocator initialises mimalloc's page map through the
        // linked `?_mi_page_map@@3PEAU?$atomic@PEAPEAUmi_page_s@@@std@@EA`.
        let block = Box::new(0u64);
        let address = (&*block as *const u64) as usize as u64;
        // SAFETY: the extern static is mimalloc's live page-map pointer.
        assert_ne!(unsafe { MI_PAGE_MAP.load(Ordering::Relaxed) } as usize, 0, "page map initialised");
        let page = super::page_meta(address).expect("the block's page is in the page map");
        assert!(page.page != 0);
        assert!(page.block_size >= size_of::<u64>() as u64, "{page:#x?}");
        assert!(page.capacity > 0 && page.used >= 1, "{page:#x?}");
        assert!(page.page_start & !0xFFFF == address & !0xFFFF, "{page:#x?}");
        assert!(in_page(address, &page), "{page:#x?}");
        assert_eq!((address - page.page_start) % page.block_size, 0, "{page:#x?}");
    }
}
