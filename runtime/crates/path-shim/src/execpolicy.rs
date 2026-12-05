//! exec 层的「统一接口」：一次 exec 里该补的**参数**，只在这里补。
//!
//! ## 为什么环境变量之外还要一层
//!
//! `gpuenv` 管得住「变量」，管不住「命令行」。而有些程序的正确启动**必须**带特定
//! 参数：Firefox 少了 `-profile <dir>` 会按入口各建一个 profile，第二个入口就会
//! 撞上同一份配置上的锁，表现是「Firefox 已在运行但没有响应」的死窗口。
//!
//! 以前这条规则写在 `doro-firefox` / `firefox-bin` 的 sh 壳里。壳的问题是**可被
//! 绕过**：Firefox 自己点「设为默认浏览器」时会用
//! `g_app_info_create_from_commandline()` 生成 `userapp-Firefox-XXXX.desktop`，
//! 里面的 Exec 直指二进制，任何 sh 壳都被跳过。把规则搬到 execve 之后，**没有
//! 任何入口能跳过它**——因为所有入口最终都要经过 execve（execv/execvp/execvpe/
//! posix_spawn/system 全部都折到这一个符号）。
//!
//! ## 规矩
//!
//! 1. **幂等**：参数已经存在就一个都不加。调用方自己给的 `-profile` 永远优先，
//!    所以「换个 profile 启动」这种用法不会被我们改掉。
//! 2. **目标必须真的存在**才注入（`-profile /opt/firefox/doro-profile` 只在那个
//!    目录确实在的时候加），否则指向不存在的目录会让 Firefox 起不来，比不加更糟。
//! 3. **认路径不认名字**：只有 guest 绝对路径命中才生效，`/tmp/evil/firefox-bin`
//!    这种不会蹭到策略。
//! 4. **可关**：`NR_EXEC_POLICY_OFF` 取真值（1/true/yes/on）时整层跳过，bisect 用。
//!
//! ## 内存
//!
//! 注入后的 argv 用 malloc 分配，由 [`ExecArgs`] 的 Drop 释放。execve 成功时进程
//! 映像被换掉，析构不会跑（也不需要跑）；只有失败返回才走到 Drop。所以不存在泄漏。

use crate::{CChar, PATH_MAX};

extern "C" {
    fn malloc(size: usize) -> *mut u8;
    fn free(ptr: *mut u8);
}

/// argv 最多看这么多项。execve 的合法参数远小于此；超出就原样放行，
/// 绝不因为「表太长」把调用方的参数截断。
const MAX_ARGS: usize = 4096;

/// Firefox 本体（真实 ELF）。Mozilla 自带的 `/opt/firefox/firefox` 是 sh 启动器，
/// 它最后 exec 的是这个路径。
const FIREFOX_BIN: &[u8] = b"/opt/firefox/firefox-bin";
/// 历史兼容：0.0.39 之前我们的壳把原 ELF 改名成这个。老容器可能还没迁移。
const FIREFOX_BIN_REAL: &[u8] = b"/opt/firefox/firefox-bin.real";
/// 统一 profile 的目录。
const FIREFOX_PROFILE: &[u8] = b"/opt/firefox/doro-profile";

/// 会被视为「调用方已经指定了 profile」的参数。命中任意一个就不再注入。
const PROFILE_FLAGS: [&[u8]; 3] = [b"-profile", b"--profile", b"-P"];

/// 注入后的 argv。`ptrs` 为空表示「没改」，调用方用原 argv。
pub struct ExecArgs {
    ptrs: *mut *const CChar,
    strings: *mut u8,
}

impl ExecArgs {
    fn none() -> ExecArgs {
        ExecArgs {
            ptrs: core::ptr::null_mut(),
            strings: core::ptr::null_mut(),
        }
    }

    pub fn as_ptr(&self, fallback: *const *const CChar) -> *const *const CChar {
        if self.ptrs.is_null() {
            fallback
        } else {
            self.ptrs
        }
    }
}

impl Drop for ExecArgs {
    fn drop(&mut self) {
        unsafe {
            if !self.strings.is_null() {
                free(self.strings);
            }
            if !self.ptrs.is_null() {
                free(self.ptrs as *mut u8);
            }
        }
    }
}

unsafe fn cstr(p: *const CChar) -> &'static [u8] {
    if p.is_null() {
        return &[];
    }
    let mut n = 0usize;
    while n < PATH_MAX && *p.add(n) as u8 != 0 {
        n += 1;
    }
    core::slice::from_raw_parts(p as *const u8, n)
}

unsafe fn argv_len(argv: *const *const CChar) -> Option<usize> {
    if argv.is_null() {
        return None;
    }
    let mut n = 0usize;
    while n < MAX_ARGS {
        if (*argv.add(n)).is_null() {
            return Some(n);
        }
        n += 1;
    }
    None
}

unsafe fn argv_has(argv: *const *const CChar, n: usize, want: &[u8]) -> bool {
    let mut i = 0usize;
    while i < n {
        if cstr(*argv.add(i)) == want {
            return true;
        }
        i += 1;
    }
    false
}

/// guest 路径是否存在（F_OK）。只用于「目录在才注入」的判断。
unsafe fn path_exists(guest: &[u8]) -> bool {
    if guest.len() + 1 >= PATH_MAX {
        return false;
    }
    let mut pz = [0u8; PATH_MAX];
    pz[..guest.len()].copy_from_slice(guest);
    let mut gp = [0u8; PATH_MAX];
    let n = match crate::abs_guest_raw(pz.as_ptr() as *const CChar, &mut gp) {
        Some(n) => n,
        None => return false,
    };
    let mut real = [0u8; PATH_MAX];
    let rn = match crate::mnt_real_path(&gp[..n], &mut real) {
        Some(rn) => rn,
        None => return false,
    };
    real[rn] = 0;
    crate::ret_or_errno(crate::syscall4(
        crate::SYS_FACCESSAT,
        crate::AT_FDCWD as usize,
        real.as_ptr() as usize,
        0, // F_OK
        0,
    )) == 0
}

unsafe fn policy_off() -> bool {
    match crate::env_lookup(b"NR_EXEC_POLICY_OFF") {
        Some(v) => matches!(
            v,
            b"1" | b"true" | b"TRUE" | b"True" | b"yes" | b"on" | b"ON"
        ),
        None => false,
    }
}

/// 把 `extra` 追加到 argv 末尾。
unsafe fn append(argv: *const *const CChar, n: usize, extra: &[&[u8]]) -> ExecArgs {
    let slots = match n.checked_add(extra.len()).and_then(|v| v.checked_add(1)) {
        Some(v) => v,
        None => return ExecArgs::none(),
    };
    let Some(ptr_bytes) = slots.checked_mul(core::mem::size_of::<*const CChar>()) else {
        return ExecArgs::none();
    };
    let mut strings_len = 0usize;
    for a in extra.iter() {
        match strings_len.checked_add(a.len() + 1) {
            Some(v) => strings_len = v,
            None => return ExecArgs::none(),
        }
    }
    let ptrs = malloc(ptr_bytes) as *mut *const CChar;
    if ptrs.is_null() {
        return ExecArgs::none();
    }
    let strings = if strings_len == 0 {
        core::ptr::null_mut()
    } else {
        malloc(strings_len)
    };
    if strings_len != 0 && strings.is_null() {
        free(ptrs as *mut u8);
        return ExecArgs::none();
    }
    let mut i = 0usize;
    while i < n {
        *ptrs.add(i) = *argv.add(i);
        i += 1;
    }
    let mut si = 0usize;
    for a in extra.iter() {
        let p = strings.add(si);
        core::ptr::copy_nonoverlapping(a.as_ptr(), p, a.len());
        si += a.len();
        *strings.add(si) = 0;
        si += 1;
        *ptrs.add(i) = p as *const CChar;
        i += 1;
    }
    *ptrs.add(i) = core::ptr::null();
    ExecArgs { ptrs, strings }
}

/// 这个 argv 描述的是一次「子进程」启动，而不是浏览器主进程。
///
/// Gecko 的渲染/GPU/RDD 进程都是同一个 `firefox-bin` 用 `-contentproc` 之类的
/// 参数再 exec 出来的。它们的 argv 里**没有** `-profile`（profile 由父进程通过
/// 管道/环境传下去），于是一条只认「有没有 profile 参数」的规则会给每个子进程
/// 都补上 `-profile <默认目录>` —— 子进程于是把自己当成一个新的浏览器实例去
/// 初始化 profile，直接 SIGSEGV。
///
/// 实测 PLE110 2026-12-05：`firefox --headless --screenshot` 每次都报
/// `process <pid> exited with status 139`、`Failed to launch tab subprocess`，
/// 换绝对独立的 profile 也一样；`NR_EXEC_POLICY_OFF=1` 立刻恢复正常出图。
/// 二分：统一接口之前的 loader（79989acd 之前）全部正常，之后全部 139。
unsafe fn argv_is_child(argv: *const *const CChar, n: usize) -> bool {
    let mut i = 0usize;
    while i < n {
        let a = cstr(*argv.add(i));
        if a == b"-contentproc" || a == b"-childID" || a == b"--childID" {
            return true;
        }
        // Chromium/Electron 风格：--type=renderer / --type=gpu-process / ...
        if a.len() > 7 && &a[..7] == b"--type=" {
            return true;
        }
        // Gecko 也认这种带类型前缀的形式。
        if a.len() > 11 && &a[..11] == b"--contentpr" {
            return true;
        }
        i += 1;
    }
    false
}

/// Firefox：统一 profile。缺了它，不同入口各建一份 profile，第二个入口会去抢
/// 同一份配置上的锁，得到一个「已在运行但没有响应」的死窗口。
///
/// **只对浏览器主进程补**：子进程由父进程指定 profile，补了反而会让它们
/// 各自初始化一份配置并崩溃（见 [`argv_is_child`]）。
unsafe fn firefox(argv: *const *const CChar) -> ExecArgs {
    let Some(n) = argv_len(argv) else {
        return ExecArgs::none();
    };
    if argv_is_child(argv, n) {
        return ExecArgs::none();
    }
    for f in PROFILE_FLAGS.iter() {
        if argv_has(argv, n, f) {
            return ExecArgs::none();
        }
    }
    if !path_exists(FIREFOX_PROFILE) {
        return ExecArgs::none();
    }
    append(argv, n, &[b"-profile", FIREFOX_PROFILE])
}

/// 统一入口：`guest_path` 是这次 exec 要跑的 guest 绝对路径。
///
/// 返回值必须绑定到一个局部变量（它持有分配的内存），调用方用
/// [`ExecArgs::as_ptr`] 取真正的指针。
pub unsafe fn ensure_args(guest_path: &[u8], argv: *const *const CChar) -> ExecArgs {
    if argv.is_null() {
        return ExecArgs::none();
    }
    let known = guest_path == FIREFOX_BIN || guest_path == FIREFOX_BIN_REAL;
    if !known {
        return ExecArgs::none();
    }
    if policy_off() {
        return ExecArgs::none();
    }
    firefox(argv)
}
