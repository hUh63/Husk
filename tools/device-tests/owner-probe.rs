//! Guest-side ownership consistency probe.
//!
//! Verifies that `fstat`, `stat`, `lstat`, and `statx` report the same owner
//! for files created in the writable guest trees. Set
//! `HUSK_OWNER_PROBE_KEEP=1` to leave the fixtures for a caller-side check.
#![no_std]
#![no_main]

use core::panic::PanicInfo;

extern "C" {
    fn open(path: *const u8, flags: i32, ...) -> i32;
    fn close(fd: i32) -> i32;
    fn unlink(path: *const u8) -> i32;
    fn fstat(fd: i32, st: *mut u8) -> i32;
    fn stat(path: *const u8, st: *mut u8) -> i32;
    fn lstat(path: *const u8, st: *mut u8) -> i32;
    fn statx(dirfd: i32, path: *const u8, flags: i32, mask: u32, out: *mut u8) -> i32;
    fn getenv(name: *const u8) -> *const u8;
    fn geteuid() -> u32;
    fn getegid() -> u32;
    fn write(fd: i32, buf: *const u8, n: usize) -> isize;
}

const O_RDWR: i32 = 2;
const O_CREAT: i32 = 0o100;
const O_TRUNC: i32 = 0o1000;
const AT_FDCWD: i32 = -100;
const STATX_BASIC_STATS: u32 = 0x7ff;
const PATH_MAX: usize = 4096;

unsafe fn out(s: &[u8]) {
    let _ = write(2, s.as_ptr(), s.len());
}

unsafe fn num(mut v: i64) {
    let mut b = [0u8; 24];
    let mut n = 0usize;
    if v == 0 {
        out(b"0");
        return;
    }
    let neg = v < 0;
    if neg {
        v = -v;
    }
    while v > 0 {
        b[n] = b'0' + (v % 10) as u8;
        v /= 10;
        n += 1;
    }
    if neg {
        out(b"-");
    }
    while n > 0 {
        n -= 1;
        let x = [b[n]];
        out(&x);
    }
}

unsafe fn check(name: &[u8], label: &[u8], ok: bool, failures: &mut usize) {
    if ok {
        out(b"PASS ");
    } else {
        out(b"FAIL ");
        *failures += 1;
    }
    out(name);
    out(b":");
    out(label);
    out(b"\n");
}

fn u32_at(buf: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([buf[at], buf[at + 1], buf[at + 2], buf[at + 3]])
}

unsafe fn build_path(dst: &mut [u8; PATH_MAX], base: *const u8, suffix: &[u8]) -> Option<usize> {
    if base.is_null() {
        return None;
    }
    let mut n = 0usize;
    while n + 1 < PATH_MAX && *base.add(n) != 0 {
        dst[n] = *base.add(n);
        n += 1;
    }
    if n == 0 {
        return None;
    }
    if dst[n - 1] != b'/' {
        if n + 1 >= PATH_MAX {
            return None;
        }
        dst[n] = b'/';
        n += 1;
    }
    for &c in suffix {
        if n + 1 >= PATH_MAX {
            return None;
        }
        dst[n] = c;
        n += 1;
    }
    dst[n] = 0;
    Some(n)
}

unsafe fn check_one(label: &[u8], path: &[u8], failures: &mut usize) {
    let fd = open(path.as_ptr(), O_RDWR | O_CREAT | O_TRUNC, 0o600u32);
    check(b"open", label, fd >= 0, failures);
    if fd < 0 {
        return;
    }

    let mut st_fd = [0u8; 256];
    let mut st_path = [0u8; 256];
    let mut st_l = [0u8; 256];
    let mut stx = [0u8; 256];
    let r_fd = fstat(fd, st_fd.as_mut_ptr());
    let r_path = stat(path.as_ptr(), st_path.as_mut_ptr());
    let r_l = lstat(path.as_ptr(), st_l.as_mut_ptr());
    let r_x = statx(AT_FDCWD, path.as_ptr(), 0, STATX_BASIC_STATS, stx.as_mut_ptr());
    check(b"fstat", label, r_fd == 0, failures);
    check(b"stat", label, r_path == 0, failures);
    check(b"lstat", label, r_l == 0, failures);
    check(b"statx", label, r_x == 0, failures);

    let expected_uid = geteuid();
    let expected_gid = getegid();
    let owners = [
        (u32_at(&st_fd, 24), u32_at(&st_fd, 28)),
        (u32_at(&st_path, 24), u32_at(&st_path, 28)),
        (u32_at(&st_l, 24), u32_at(&st_l, 28)),
        (u32_at(&stx, 20), u32_at(&stx, 24)),
    ];
    let consistent = owners.iter().all(|o| *o == owners[0]);
    check(b"owner-consistent", label, consistent, failures);
    let expected = owners[0] == (expected_uid, expected_gid);
    check(b"owner-is-process", label, expected, failures);

    out(b"owner=");
    num(owners[0].0 as i64);
    out(b":");
    num(owners[0].1 as i64);
    out(b"\n");
    let _ = close(fd);
}

#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    let mut failures = 0usize;
    let uid = geteuid();
    out(b"uid=");
    num(uid as i64);
    out(b"\n");

    check_one(b"/tmp", b"/tmp/.husk-owner-probe\0", &mut failures);

    if let Some(home) = {
        let p = getenv(b"HOME\0".as_ptr());
        let mut b = [0u8; PATH_MAX];
        build_path(&mut b, p, b".husk-owner-probe").map(|_| b)
    } {
        let n = {
            let mut i = 0usize;
            while i < PATH_MAX && home[i] != 0 {
                i += 1;
            }
            i + 1
        };
        check_one(b"HOME", &home[..n], &mut failures);
    } else {
        check(b"HOME", b"missing-HOME", false, &mut failures);
    }

    if let Some(runtime) = {
        let p = getenv(b"XDG_RUNTIME_DIR\0".as_ptr());
        let mut b = [0u8; PATH_MAX];
        build_path(&mut b, p, b"husk-owner-probe").map(|_| b)
    } {
        let n = {
            let mut i = 0usize;
            while i < PATH_MAX && runtime[i] != 0 {
                i += 1;
            }
            i + 1
        };
        check_one(b"runtime", &runtime[..n], &mut failures);
    } else {
        check(b"runtime", b"missing-XDG_RUNTIME_DIR", false, &mut failures);
    }

    let keep = getenv(b"HUSK_OWNER_PROBE_KEEP\0".as_ptr());
    if keep.is_null() || *keep != b'1' {
        let _ = unlink(b"/tmp/.husk-owner-probe\0".as_ptr());
        if let Some(home) = {
            let p = getenv(b"HOME\0".as_ptr());
            let mut b = [0u8; PATH_MAX];
            build_path(&mut b, p, b".husk-owner-probe").map(|_| b)
        } {
            let mut i = 0usize;
            while i < PATH_MAX && home[i] != 0 {
                i += 1;
            }
            let _ = unlink(home[..=i].as_ptr());
        }
        if let Some(runtime) = {
            let p = getenv(b"XDG_RUNTIME_DIR\0".as_ptr());
            let mut b = [0u8; PATH_MAX];
            build_path(&mut b, p, b"husk-owner-probe").map(|_| b)
        } {
            let mut i = 0usize;
            while i < PATH_MAX && runtime[i] != 0 {
                i += 1;
            }
            let _ = unlink(runtime[..=i].as_ptr());
        }
    }

    out(b"#checks=21 fail=");
    num(failures as i64);
    out(b"\n");
    core::arch::asm!("mov x8, #94", "svc #0", in("x0") failures as usize, options(noreturn));
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    unsafe {
        out(b"PANIC\n");
        core::arch::asm!("mov x8, #94", "svc #0", in("x0") 99usize, options(noreturn));
    }
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
