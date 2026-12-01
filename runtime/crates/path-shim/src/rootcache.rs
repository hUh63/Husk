//! The guest's own `/etc/ld.so.cache`.
//!
//! glibc reads its cache from a *literal* path, with a direct call inside
//! `ld.so` (`_dl_load_cache_lookup` -> `_dl_sysdep_read_whole_file`). That call
//! is not a GOT slot, so the path shim can never intercept it, and at that point
//! in the process the shim is not installed anyway. The loader therefore reads
//! the *Android host's* `/etc/ld.so.cache`, which does not exist, and every
//! entry `husk-ldconfig` writes (1100+ of them) goes unread: a library that is
//! only reachable through the cache - a private `.so` in `/opt/...`, as shipped
//! by Firefox - fails with `cannot open shared object file` even though
//! `ldconfig -p` lists it (evidence 141 §1, LEDGER 0.0.39).
//!
//! `nr-tools embed` repoints that single `bl` here, so the loader stops at this
//! function instead, and gets the guest's cache with every absolute path
//! rewritten to where it really is on the host (`$NR_ROOTFS/opt/...`).
//!
//! The rewriting is not cosmetic. The loader opens the path it reads out of the
//! cache with its *own* open, not through libc, so an unmapped guest path such
//! as `/opt/cachetest/libctest.so` is looked for at the filesystem root and
//! fails. Measured on RMX3357: with the cache redirected but the paths left
//! alone, `LD_DEBUG=libs` printed `search cache=/etc/ld.so.cache` and then
//! `cannot open shared object file`; the same binary links and runs with the
//! paths prefixed.
//!
//! Constraints that follow from being called that early:
//!
//!   * the call for the *startup* dependency set happens before `nr_boot`, so
//!     no GOT slot is usable: every system call here is a raw `svc`, and no
//!     `memcpy`/`memset` may be emitted (both are imports of this object - the
//!     first version of this file segfaulted at execve because `[0u8; 4096]`
//!     lowered to a `memset` through an unrelocated GOT slot). Buffers are
//!     `MaybeUninit` and every byte is copied by hand;
//!   * no static may be written either: the shim's writable segment is still
//!     mapped read-only at that point, so the rewritten cache lives in its own
//!     anonymous mapping;
//!   * `environ` is not set up yet, so `NR_ROOTFS` is read from
//!     `/proc/self/environ` with a raw `openat`;
//!   * the contract is glibc's: an `mmap`ed region whose size is written to
//!     `*sizep`, and `MAP_FAILED` on any failure. The caller `munmap`s it later,
//!     so the region must be the cache itself, never a stack copy;
//!   * anything unexpected in the file (another magic, a mismatched size, a
//!     string table that is not laid out soname/path/soname/path...) returns
//!     `MAP_FAILED` after falling back to the file the loader asked for, i.e.
//!     exactly the behaviour before this hook existed.

use core::ffi::c_void;
use core::mem::MaybeUninit;

type CInt = i32;

const PATH_MAX: usize = 4096;
const ENV_MAX: usize = 8192;

const AT_FDCWD: usize = (-100i64) as usize;
const SYS_OPENAT: usize = 56;
const SYS_CLOSE: usize = 57;
const SYS_PREAD64: usize = 67;
const SYS_FSTAT: usize = 80;
const SYS_MMAP: usize = 222;
const SYS_MUNMAP: usize = 215;

const O_RDONLY: usize = 0;
const O_CLOEXEC: usize = 0o2000000;
const MAP_PRIVATE: usize = 2;
const MAP_ANONYMOUS: usize = 0x20;
const MAP_FAILED: isize = -1;
const PROT_READ: usize = 1;
const PROT_WRITE: usize = 2;

const S_IFMT: u32 = 0o170000;
const S_IFREG: u32 = 0o100000;

/// `struct stat` on aarch64: `st_mode` at 16, `st_size` at 48, 128 bytes total.
const STAT_SIZE: usize = 128;
const STAT_MODE_OFF: usize = 16;
const STAT_SIZE_OFF: usize = 48;

/// `glibc-ld.so.cache` 1.1: 48-byte header, 24-byte entries, string table.
const MAGIC: &[u8] = b"glibc-ld.so.cache1.1";
const HEADER: usize = 48;
const ENTRY: usize = 24;

const KEY: &[u8] = b"NR_ROOTFS=";
const TAIL: &[u8] = b"/etc/ld.so.cache";

unsafe fn sc(n: usize, a: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> isize {
    let ret: isize;
    core::arch::asm!("svc 0", in("x8") n, in("x0") a, in("x1") b, in("x2") c, in("x3") d,
        in("x4") e, in("x5") f, lateout("x0") ret, options(nostack));
    ret
}

unsafe fn open_ro(path: *const u8) -> CInt {
    sc(
        SYS_OPENAT,
        AT_FDCWD,
        path as usize,
        O_RDONLY | O_CLOEXEC,
        0,
        0,
        0,
    ) as CInt
}

unsafe fn close_(fd: CInt) {
    sc(SYS_CLOSE, fd as usize, 0, 0, 0, 0, 0);
}

unsafe fn u32_at(p: *const u8, o: usize) -> u32 {
    core::ptr::read_unaligned(p.add(o) as *const u32)
}

unsafe fn u64_at(p: *const u8, o: usize) -> u64 {
    core::ptr::read_unaligned(p.add(o) as *const u64)
}

unsafe fn put_u32(p: *mut u8, o: usize, v: u32) {
    core::ptr::write_unaligned(p.add(o) as *mut u32, v);
}

unsafe fn put_u64(p: *mut u8, o: usize, v: u64) {
    core::ptr::write_unaligned(p.add(o) as *mut u64, v);
}

/// `yes` if `hay[at..at+needle.len()] == needle`, byte by byte: `bcmp` would be
/// a call, and this runs before any call would work.
unsafe fn match_at(hay: *const u8, at: usize, needle: &[u8]) -> bool {
    let mut i = 0usize;
    while i < needle.len() {
        if *hay.add(at + i) != needle[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Copy one NUL-terminated string from `src[so..]` to `dst[doff..]`, advancing
/// both cursors past the NUL. Returns false if `dst` would overflow `cap`.
unsafe fn copy_cstr(
    src: *const u8,
    so: &mut usize,
    dst: *mut u8,
    doff: &mut usize,
    cap: usize,
) -> bool {
    loop {
        if *doff >= cap {
            return false;
        }
        let c = *src.add(*so);
        *dst.add(*doff) = c;
        *so += 1;
        *doff += 1;
        if c == 0 {
            return true;
        }
    }
}

/// `$NR_ROOTFS/etc/ld.so.cache`, NUL-terminated into `buf`; also hands back the
/// root itself, which is the prefix every path in the cache needs.
///
/// Returns the length of the path without the NUL. `None` means "not one of
/// ours" (no `NR_ROOTFS` in the environment), which is the signal to fall back
/// to the path the loader asked for.
unsafe fn rootfs_cache_path(buf: *mut u8, root_len: &mut usize) -> Option<usize> {
    let mut env = MaybeUninit::<[u8; ENV_MAX]>::uninit();
    let envp = env.as_mut_ptr() as *mut u8;
    let fd = open_ro(b"/proc/self/environ\0".as_ptr());
    if fd < 0 {
        return None;
    }
    let mut have = 0usize;
    while have < ENV_MAX {
        let r = sc(
            SYS_PREAD64,
            fd as usize,
            envp.add(have) as usize,
            ENV_MAX - have,
            have,
            0,
            0,
        );
        if r <= 0 {
            break;
        }
        have += r as usize;
    }
    close_(fd);
    if have == 0 {
        return None;
    }

    let mut i = 0usize;
    loop {
        if i >= have {
            return None;
        }
        let mut end = i;
        while end < have && *envp.add(end) != 0 {
            end += 1;
        }
        if end > i + KEY.len() && match_at(envp, i, KEY) {
            let root = i + KEY.len();
            let rlen = end - root;
            // A relative or empty root would resolve against whatever cwd this
            // process happens to have; refuse rather than read an unrelated file.
            if rlen == 0 || *envp.add(root) != b'/' {
                return None;
            }
            if rlen + TAIL.len() + 1 > PATH_MAX {
                return None;
            }
            let mut k = 0usize;
            while k < rlen {
                *buf.add(k) = *envp.add(root + k);
                k += 1;
            }
            while k < rlen + TAIL.len() {
                *buf.add(k) = TAIL[k - rlen];
                k += 1;
            }
            *buf.add(rlen + TAIL.len()) = 0;
            *root_len = rlen;
            return Some(rlen + TAIL.len());
        }
        i = end + 1;
    }
}

/// glibc's `_dl_sysdep_read_whole_file`: mmap a regular file read-only.
/// `MAP_FAILED` on anything that is not a readable regular file.
unsafe fn read_whole(path: *const u8, sizep: *mut usize, prot: CInt) -> isize {
    let fd = open_ro(path);
    if fd < 0 {
        return MAP_FAILED;
    }
    let mut st = MaybeUninit::<[u8; STAT_SIZE]>::uninit();
    let stp = st.as_mut_ptr() as *mut u8;
    let mut result = MAP_FAILED;
    if sc(SYS_FSTAT, fd as usize, stp as usize, 0, 0, 0, 0) >= 0 {
        let mode = u32_at(stp, STAT_MODE_OFF);
        let size = u64_at(stp, STAT_SIZE_OFF);
        if mode & S_IFMT == S_IFREG && size > 0 {
            let p = sc(
                SYS_MMAP,
                0,
                size as usize,
                (prot as usize) & 0x7,
                MAP_PRIVATE,
                fd as usize,
                0,
            );
            if p != MAP_FAILED {
                *sizep = size as usize;
                result = p;
            }
        }
    }
    close_(fd);
    core::mem::forget(st);
    result
}

/// The guest cache, with every absolute path replaced by its host location.
///
/// The file `husk-ldconfig` writes is `header / nlibs * 24 / strings`, entries
/// sorted by soname, each entry carrying absolute offsets into the string table
/// (`flags`, `key`, `value`, `osversion`, `hwcap`). Only the strings that are
/// paths need to change, and the writer lays them out soname/path per entry, so
/// a single forward pass can rewrite both the strings and the offsets - with an
/// assertion at every step: the moment the file does not look like that, this
/// returns `MAP_FAILED` and the loader keeps its previous behaviour.
unsafe fn guest_cache(
    src: *const u8,
    size: usize,
    root: *const u8,
    root_len: usize,
    sizep: *mut usize,
) -> isize {
    if size < HEADER + ENTRY {
        return MAP_FAILED;
    }
    if !match_at(src, 0, MAGIC) {
        return MAP_FAILED;
    }
    let nlibs = u32_at(src, 20) as usize;
    let len_strings = u32_at(src, 24) as usize;
    if nlibs == 0 || len_strings == 0 {
        return MAP_FAILED;
    }
    let str_off = HEADER + nlibs * ENTRY;
    if str_off + len_strings != size {
        return MAP_FAILED;
    }

    // How much the prefixing adds: one prefix per path string.
    let mut grown = 0usize;
    let mut o = str_off;
    while o < size {
        if *src.add(o) == b'/' {
            grown += root_len;
        }
        while o < size && *src.add(o) != 0 {
            o += 1;
        }
        o += 1;
    }
    let new_size = str_off + len_strings + grown;

    let dst = sc(
        SYS_MMAP,
        0,
        new_size,
        PROT_READ | PROT_WRITE,
        MAP_PRIVATE | MAP_ANONYMOUS,
        usize::MAX, // fd = -1
        0,
    );
    if dst == MAP_FAILED {
        return MAP_FAILED;
    }
    let d = dst as *mut u8;

    // header, byte for byte, with the new string-table length
    let mut i = 0usize;
    while i < HEADER {
        *d.add(i) = *src.add(i);
        i += 1;
    }
    put_u32(d, 24, (len_strings + grown) as u32);

    let mut so = str_off;
    let mut doff = str_off;
    let mut n = 0usize;
    while n < nlibs {
        let e = HEADER + n * ENTRY;
        let key = u32_at(src, e + 4) as usize;
        let value = u32_at(src, e + 8) as usize;
        // The writer's layout: this entry's soname is the next string, and its
        // path follows it. A file that does not match is not one we understand.
        if key != so {
            sc(SYS_MUNMAP, dst as usize, new_size, 0, 0, 0, 0);
            return MAP_FAILED;
        }
        let key_new = doff;
        if !copy_cstr(src, &mut so, d, &mut doff, new_size) {
            sc(SYS_MUNMAP, dst as usize, new_size, 0, 0, 0, 0);
            return MAP_FAILED;
        }
        if value != so {
            sc(SYS_MUNMAP, dst as usize, new_size, 0, 0, 0, 0);
            return MAP_FAILED;
        }
        let value_new = doff;
        if *src.add(so) == b'/' {
            let mut k = 0usize;
            while k < root_len {
                *d.add(doff) = *root.add(k);
                doff += 1;
                k += 1;
            }
        }
        if !copy_cstr(src, &mut so, d, &mut doff, new_size) {
            sc(SYS_MUNMAP, dst as usize, new_size, 0, 0, 0, 0);
            return MAP_FAILED;
        }
        put_u32(d, e, u32_at(src, e));
        put_u32(d, e + 4, key_new as u32);
        put_u32(d, e + 8, value_new as u32);
        put_u32(d, e + 12, u32_at(src, e + 12));
        put_u64(d, e + 16, u64_at(src, e + 16));
        n += 1;
    }
    // Anything left over means the file is not laid out the way it was counted.
    if so != size || doff != new_size {
        sc(SYS_MUNMAP, dst as usize, new_size, 0, 0, 0, 0);
        return MAP_FAILED;
    }
    *sizep = new_size;
    // The file mapping is ours alone: the loader has not seen it yet.
    sc(SYS_MUNMAP, src as usize, size, 0, 0, 0, 0);
    dst
}

/// Replacement for `_dl_sysdep_read_whole_file` at the cache call site.
///
/// `file` is the loader's own literal (`/etc/ld.so.cache`, a host path). The
/// guest's cache wins when `NR_ROOTFS` is set; anything else - no `NR_ROOTFS`,
/// no cache file, an unexpected format - falls back to the argument, which is
/// exactly the behaviour before this hook existed.
#[no_mangle]
pub unsafe extern "C" fn nr_read_rootfs_cache(
    file: *const u8,
    sizep: *mut usize,
    prot: CInt,
) -> *mut c_void {
    let mut path = MaybeUninit::<[u8; PATH_MAX]>::uninit();
    let pathp = path.as_mut_ptr() as *mut u8;
    let mut root_len = 0usize;
    let r = if rootfs_cache_path(pathp, &mut root_len).is_some() {
        let m = read_whole(pathp, sizep, PROT_READ as CInt);
        if m == MAP_FAILED {
            MAP_FAILED
        } else {
            let size = *sizep;
            guest_cache(m as *const u8, size, pathp, root_len, sizep)
        }
    } else {
        MAP_FAILED
    };
    let out = if r != MAP_FAILED {
        r
    } else {
        read_whole(file, sizep, prot)
    };
    core::mem::forget(path);
    out as *mut c_void
}
