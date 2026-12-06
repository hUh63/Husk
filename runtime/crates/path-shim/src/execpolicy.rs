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
//! 里面的 Exec 直指二进制，任何 sh 壳都被跳过。
//!
//! ## 覆盖面（写清楚，别再写成"没有入口能跳过"）
//!
//! - `execv` / `execvp` / `execvpe` / `posix_spawn` / `system` → 最终折到 `execve` 钩子：**覆盖**
//! - `execveat` → 本文件外的钩子把它折成一次 `execve`（含 dirfd 相对路径解析）：**覆盖**
//! - `execveat(AT_EMPTY_PATH)` / `fexecve` → 返回 `ENOSYS`，glibc 回退到
//!   `/proc/self/fd/N` 再走 `execve`：**靠回退覆盖**，本身不注入
//! - 直接 `syscall(SYS_execveat, …)`：**不覆盖**（内核层没有拦截点）
//!
//! ## 保底（fail-open —— 宁可少补，不可把应用弄起不来）
//!
//! 1. 任何一步拿不准（分配失败、目标不可读、规则判断所需文件缺失）→ **原样放行**，
//!    不注入，并写一条 `skip|…` 日志。
//! 2. 特征判断要求目标本身是 ELF（`\x7fELF`）。同目录有 `chrome-sandbox` 但目标
//!    是 shell 脚本时不再补 `--no-sandbox`——那会把脚本的 `$1` 变成 `--no-sandbox`。
//! 3. 注入前先查参数是否已存在：调用方给的永远优先，永不覆盖。
//! 4. `NR_EXEC_POLICY_OFF=1` 整层关掉（bisect 用）。
//!
//! ## 特征表（改规则只改这里 + 对应的 `*_like()`）
//!
//! | 特征 | 判定位置 | 动作 |
//! | --- | --- | --- |
//! | 同目录存在 `chrome-sandbox` **且目标为 ELF** | `chromium_like()` 规则 1 | 补 `--no-sandbox` |
//! | basename ∈ {chrome, chromium, electron, brave, msedge, …} | `chromium_like()` 规则 2 | 补 `--no-sandbox` |
//! | guest 路径 == `/opt/firefox/firefox-bin[.real]` **且非子进程** | `ensure_args()` | 补 `-profile /opt/firefox/doro-profile` |
//! | 其余（含 Claude Code 这类单文件 ELF、纯 CLI） | — | **不注入**，只记日志 |
//!
//! 日志：`<rootfs>/tmp/nr-execpolicy.log`，一行一条
//! `execpolicy|<pid>|<inject\|skip\|off>|<family>|<arg>|<path>`。
//! `NR_EXEC_POLICY_LOG=off` 关掉。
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

use crate::{CChar, CInt, PATH_MAX};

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

/// Chromium 系每个发行版都在可执行文件旁边放一个 setuid 沙箱辅助程序。
/// 它是判断「这个二进制是不是 Chromium 系」最可靠的信号 —— 比名字可靠，
/// Electron 应用的可执行文件名五花八门（electron / 某 App 自己的名字）。
const CHROME_SANDBOX_NAME: &[u8] = b"/chrome-sandbox";
/// Crashpad's helper is an ELF in the Chromium directory, but it does not parse
/// Chromium browser switches. Treating it as the browser caused a noisy
/// `unrecognized option '--no-sandbox'` on every Claude/VSCode launch.
const CHROME_CRASHPAD: &[u8] = b"chrome_crashpad_handler";
/// 名字兜底：发行版自带的 Chromium/Chrome 不一定被我们扫到沙箱文件
/// （比如包管理器把它放在 ../chrome-sandbox），再按 basename 认一次。
const CHROME_BINARIES: [&[u8]; 10] = [
    b"chrome",
    b"chromium",
    b"chromium-browser",
    b"google-chrome",
    b"google-chrome-stable",
    b"electron",
    b"brave",
    b"brave-browser",
    b"msedge",
    b"microsoft-edge",
];
const NO_SANDBOX: &[u8] = b"--no-sandbox";
/// Android seccomp 下 utility 子进程会 SIGSEGV；把 Network Service 收回浏览器
/// 进程是目前唯一稳定的兼容路径。
const NETWORK_IN_PROCESS: &[u8] = b"--enable-features=NetworkServiceInProcess2";
const NETWORK_IN_PROCESS_FEATURE: &[u8] = b"NetworkServiceInProcess2";
const IN_PROCESS_GPU: &[u8] = b"--in-process-gpu";
/// Electron 默认会触发 gnome-keyring 的新密钥环交互；容器里没有用户可操作的
/// 桌面会话时窗口会被模态框卡死。Chromium 自己的 basic store 不依赖 keyring。
const PASSWORD_STORE_BASIC: &[u8] = b"--password-store=basic";
const PASSWORD_STORE_PREFIX: &[u8] = b"--password-store=";
const ENABLE_FEATURES_PREFIX: &[u8] = b"--enable-features=";
const DISABLE_FEATURES_PREFIX: &[u8] = b"--disable-features=";
const OZONE_PLATFORM_PREFIX: &[u8] = b"--ozone-platform=";
const OZONE_WAYLAND: &[u8] = b"--ozone-platform=wayland";
const USE_GL_PREFIX: &[u8] = b"--use-gl=";
const DISABLE_GPU: &[u8] = b"--disable-gpu";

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

/// 找最后一个以 `prefix` 开头的 argv 项。Chromium 对重复 switch 的取值行为
/// 依版本而异，统一按“最后一项生效”处理，避免把调用方的特性表覆盖掉。
unsafe fn argv_find_prefix(
    argv: *const *const CChar,
    n: usize,
    prefix: &[u8],
) -> Option<(usize, &'static [u8])> {
    let mut found = None;
    let mut i = 0usize;
    while i < n {
        let a = cstr(*argv.add(i));
        if a.len() >= prefix.len() && &a[..prefix.len()] == prefix {
            found = Some((i, a));
        }
        i += 1;
    }
    found
}

fn csv_has_token(list: &[u8], token: &[u8]) -> bool {
    let mut start = 0usize;
    while start <= list.len() {
        let end = list[start..]
            .iter()
            .position(|b| *b == b',')
            .map(|i| start + i)
            .unwrap_or(list.len());
        if &list[start..end] == token {
            return true;
        }
        if end == list.len() {
            break;
        }
        start = end + 1;
    }
    false
}

unsafe fn argv_has_csv_token(
    argv: *const *const CChar,
    n: usize,
    prefix: &[u8],
    token: &[u8],
) -> bool {
    let mut i = 0usize;
    while i < n {
        let a = cstr(*argv.add(i));
        if a.len() >= prefix.len()
            && &a[..prefix.len()] == prefix
            && csv_has_token(&a[prefix.len()..], token)
        {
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

/// 把 `extra` 插到 argv[0] 之后。Chromium 的 zygote/utility 入口在部分
/// Electron 打包里只在前部开关阶段读取 `--no-sandbox`；追加到末尾会出现
/// “参数在 argv 里但 setuid sandbox 仍然启动”的假生效。
unsafe fn prepend(argv: *const *const CChar, n: usize, extra: &[&[u8]]) -> ExecArgs {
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
    if n > 0 {
        *ptrs.add(i) = *argv.add(0);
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
    let mut j = 1usize;
    while j < n {
        *ptrs.add(i) = *argv.add(j);
        i += 1;
        j += 1;
    }
    *ptrs.add(i) = core::ptr::null();
    ExecArgs { ptrs, strings }
}

/// 复制 argv，同时替换一项并把若干项插到 argv[0] 后。用于合并已有的
/// `--enable-features=`，既不丢调用方特性，也不制造重复 switch。
unsafe fn rewrite(
    argv: *const *const CChar,
    n: usize,
    extra: &[&[u8]],
    replace_at: usize,
    replace_value: &[u8],
) -> ExecArgs {
    if replace_at >= n {
        return ExecArgs::none();
    }
    let slots = match n.checked_add(extra.len()).and_then(|v| v.checked_add(1)) {
        Some(v) => v,
        None => return ExecArgs::none(),
    };
    let Some(ptr_bytes) = slots.checked_mul(core::mem::size_of::<*const CChar>()) else {
        return ExecArgs::none();
    };
    let mut strings_len = replace_value.len() + 1;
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
    let strings = malloc(strings_len);
    if strings.is_null() {
        free(ptrs as *mut u8);
        return ExecArgs::none();
    }
    let mut si = 0usize;
    let mut i = 0usize;
    if n > 0 {
        *ptrs.add(i) = *argv.add(0);
        i += 1;
    }
    for a in extra.iter() {
        let p = strings.add(si);
        core::ptr::copy_nonoverlapping(a.as_ptr(), p, a.len());
        si += a.len();
        *strings.add(si) = 0;
        si += 1;
        *ptrs.add(i) = p as *const CChar;
        i += 1;
    }
    let mut j = 1usize;
    while j < n {
        if j == replace_at {
            let p = strings.add(si);
            core::ptr::copy_nonoverlapping(replace_value.as_ptr(), p, replace_value.len());
            si += replace_value.len();
            *strings.add(si) = 0;
            si += 1;
            *ptrs.add(i) = p as *const CChar;
        } else {
            *ptrs.add(i) = *argv.add(j);
        }
        i += 1;
        j += 1;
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
        // 保底：profile 目录不在就不补，但必须留痕——否则「多入口抢锁」
        // 那个老毛病回来时，日志里什么都看不到。
        exec_log(&[b"skip", b"firefox", b"no-profile-dir", FIREFOX_BIN]);
        return ExecArgs::none();
    }
    let out = append(argv, n, &[b"-profile", FIREFOX_PROFILE]);
    if out.ptrs.is_null() {
        exec_log(&[b"skip", b"firefox", b"alloc-failed", FIREFOX_BIN]);
    } else {
        exec_log(&[b"inject", b"firefox", b"-profile", FIREFOX_BIN]);
    }
    out
}

/// 路径最后一段。
fn basename(p: &[u8]) -> &[u8] {
    let mut i = p.len();
    while i > 0 {
        if p[i - 1] == b'/' {
            return &p[i..];
        }
        i -= 1;
    }
    p
}

/// 决策日志：一行一条，落在 guest 的 `/tmp/nr-execpolicy.log`。
///
/// 存在的理由：今天这套「统一接口」已经两次需要靠事后推理才知道"到底补没补、
/// 补给了谁"。一条日志比一次二分便宜。默认开（每次注入一条，不刷屏）；
/// `NR_EXEC_POLICY_LOG=off` 关掉。
unsafe fn exec_log(parts: &[&[u8]]) {
    if let Some(v) = crate::env_lookup(b"NR_EXEC_POLICY_LOG") {
        if v == b"off" || v == b"0" || v == b"false" {
            return;
        }
    }
    let root = crate::guest_root();
    let suf = b"/tmp/nr-execpolicy.log";
    if root.is_empty() || root.len() + suf.len() + 1 >= PATH_MAX {
        return;
    }
    let mut p = [0u8; PATH_MAX];
    p[..root.len()].copy_from_slice(root);
    p[root.len()..root.len() + suf.len()].copy_from_slice(suf);
    p[root.len() + suf.len()] = 0;
    // O_WRONLY|O_CREAT|O_APPEND, 0644
    let fd = crate::syscall4(
        crate::SYS_OPENAT,
        crate::AT_FDCWD as usize,
        p.as_ptr() as usize,
        (1 | 0o100 | 0o2000) as usize,
        0o644,
    );
    if fd < 0 {
        return;
    }
    crate::write_all(fd as CInt, b"execpolicy|");
    let mut d = [0u8; 12];
    let mut v = crate::syscall4(crate::SYS_GETPID, 0, 0, 0, 0) as u64;
    let mut k = d.len();
    if v == 0 {
        k -= 1;
        d[k] = b'0';
    }
    while v > 0 {
        k -= 1;
        d[k] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    crate::write_all(fd as CInt, b"pid=");
    crate::write_all(fd as CInt, &d[k..]);
    for part in parts.iter() {
        crate::write_all(fd as CInt, b"|");
        crate::write_all(fd as CInt, part);
    }
    crate::write_all(fd as CInt, b"\n");
    crate::syscall4(crate::SYS_CLOSE, fd as usize, 0, 0, 0);
}

/// 目标本身是不是 ELF（`\x7fELF`）。
///
/// 保底的第二条：只按"目录里有 chrome-sandbox"就补 `--no-sandbox`，会把同目录下
/// 的 shell 脚本也补上，脚本的 `$1` 于是变成 `--no-sandbox`——静默、难查。
unsafe fn is_elf(guest: &[u8]) -> bool {
    if guest.len() + 1 >= PATH_MAX {
        return false;
    }
    let mut pz = [0u8; PATH_MAX];
    pz[..guest.len()].copy_from_slice(guest);
    pz[guest.len()] = 0;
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
    // O_RDONLY|O_CLOEXEC
    let fd = crate::syscall4(
        crate::SYS_OPENAT,
        crate::AT_FDCWD as usize,
        real.as_ptr() as usize,
        0o2000000,
        0,
    );
    if fd < 0 {
        return false;
    }
    let mut b = [0u8; 4];
    let r = crate::syscall4(crate::SYS_READ, fd as usize, b.as_mut_ptr() as usize, 4, 0);
    crate::syscall4(crate::SYS_CLOSE, fd as usize, 0, 0, 0);
    r == 4 && b == *b"\x7fELF"
}

/// 静态链接的 ELF：是 ELF，但**没有 `PT_INTERP`**。
///
/// 为什么单独判定：静态程序不加载 `libld.so`，GOT 槽位和 libc 层的 syscall 折返
/// 一条都碰不到它，它拿到的 guest 路径原样进内核。实测（PLE110 / Android 16）：
/// ChatGPT 桌面端自带的 `/usr/lib/chatgpt/resources/codex`（287 MB 静态 Rust
/// 二进制）启动时依次 `mkdirat("/home/husk/.codex")` → ENOENT、`mkdirat("/home")`
/// → EROFS（Android 的 `/` 是只读挂载），于是它的 sqlite 状态初始化失败，
/// 桌面端直接 "bootstrap failed to start the main app"。
///
/// 这里只做**判定**：命中后由 `ExecEnv::prepare` 给它一套真实路径，
/// 而不是给某个应用写特判。
///
/// 保守取值，全部 fail-open（判不出来就返回 false，按动态程序处理）：
/// 只认 64 位小端 ELF；`e_phnum` 上限 512；读失败一律 false。
pub unsafe fn static_elf(guest: &[u8]) -> bool {
    if guest.is_empty() || guest.len() + 1 >= PATH_MAX {
        return false;
    }
    let mut pz = [0u8; PATH_MAX];
    pz[..guest.len()].copy_from_slice(guest);
    pz[guest.len()] = 0;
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
    let fd = crate::syscall4(
        crate::SYS_OPENAT,
        crate::AT_FDCWD as usize,
        real.as_ptr() as usize,
        0o2000000, // O_RDONLY|O_CLOEXEC
        0,
    );
    if fd < 0 {
        return false;
    }
    let mut h = [0u8; 64];
    let got = crate::syscall4(
        crate::SYS_READ,
        fd as usize,
        h.as_mut_ptr() as usize,
        64,
        0,
    );
    if got != 64 || h[0..4] != *b"\x7fELF" || h[4] != 2 || h[5] != 1 {
        crate::syscall4(crate::SYS_CLOSE, fd as usize, 0, 0, 0);
        return false;
    }
    let phoff = u64::from_le_bytes([
        h[0x20], h[0x21], h[0x22], h[0x23], h[0x24], h[0x25], h[0x26], h[0x27],
    ]);
    let phentsize = u16::from_le_bytes([h[0x36], h[0x37]]) as usize;
    let phnum = u16::from_le_bytes([h[0x38], h[0x39]]) as usize;
    if phentsize < 4 || phnum == 0 || phnum > 512 {
        crate::syscall4(crate::SYS_CLOSE, fd as usize, 0, 0, 0);
        return false;
    }
    let mut has_interp = false;
    let mut i = 0usize;
    while i < phnum {
        let off = phoff as usize + i * phentsize;
        let mut t = [0u8; 4];
        let r = crate::syscall4(
            crate::SYS_PREAD64,
            fd as usize,
            t.as_mut_ptr() as usize,
            4,
            off,
        );
        if r == 4 && t == [3, 0, 0, 0] {
            has_interp = true;
            break;
        }
        i += 1;
    }
    crate::syscall4(crate::SYS_CLOSE, fd as usize, 0, 0, 0);
    !has_interp
}

/// 命中静态 ELF 时留一条账，bisect 的时候最想知道的就是"这条有没有生效"。
pub unsafe fn log_static(guest: &[u8]) {
    exec_log(&[b"static-elf", b"real-paths", guest]);
}

/// `guest_path` 的同级目录里有没有 `name`（`name` 可以带 `/`，如 `resources/app.asar`）。
unsafe fn sibling_exists(guest_path: &[u8], name: &[u8]) -> bool {
    if guest_path.len() < 2 || name.is_empty() {
        return false;
    }
    let mut i = guest_path.len();
    while i > 1 {
        i -= 1;
        if guest_path[i] == b'/' {
            let dir = &guest_path[..i];
            if dir.len() + 1 + name.len() < PATH_MAX {
                let mut pz = [0u8; PATH_MAX];
                pz[..dir.len()].copy_from_slice(dir);
                pz[dir.len()] = b'/';
                pz[dir.len() + 1..dir.len() + 1 + name.len()].copy_from_slice(name);
                return path_exists(&pz[..dir.len() + 1 + name.len()]);
            }
            return false;
        }
    }
    false
}

/// 这个二进制是不是 Chromium 系（Chrome / Chromium / Electron 应用）。
unsafe fn chromium_like(guest_path: &[u8]) -> bool {
    let base = basename(guest_path);
    if base == CHROME_CRASHPAD {
        exec_log(&[b"skip", b"chromium", b"crashpad-helper", guest_path]);
        return false;
    }
    // 1) 同目录下有 chrome-sandbox —— Electron/Chromium 打包的通用特征。
    if guest_path.len() > 1 {
        let mut i = guest_path.len();
        while i > 1 {
            i -= 1;
            if guest_path[i] == b'/' {
                let dir = &guest_path[..i];
                if dir.len() + CHROME_SANDBOX_NAME.len() < PATH_MAX {
                    let mut pz = [0u8; PATH_MAX];
                    pz[..dir.len()].copy_from_slice(dir);
                    pz[dir.len()..dir.len() + CHROME_SANDBOX_NAME.len()]
                        .copy_from_slice(CHROME_SANDBOX_NAME);
                    if path_exists(&pz[..dir.len() + CHROME_SANDBOX_NAME.len()]) {
                        // 保底：同目录有沙箱辅助程序，但目标不是 ELF（脚本/包装器）
                        // 时不能补参，否则参数会落到脚本的 $1 上。
                        if is_elf(guest_path) {
                            return true;
                        }
                        exec_log(&[b"skip", b"chromium", b"dir/sandbox-but-not-elf", guest_path]);
                        return false;
                    }
                }
                break;
            }
        }
    }
    // 2) 名字兜底。
    for b in CHROME_BINARIES.iter() {
        if base == *b {
            return true;
        }
    }
    // 3) 结构特征：同目录有 Chromium 的资源包，或 Electron 的 `resources/app.asar`。
    //
    // 只按名字 + chrome-sandbox 认是不够的：ChatGPT 桌面端
    // （`/usr/lib/chatgpt/ChatGPT`）名字不在表里、目录里也没有 chrome-sandbox，
    // 于是点图标启动时没人给它补 `--no-sandbox`，直接
    // `FATAL: No usable sandbox!` + SIGTRAP（rc=133）。这两个文件是 Chromium /
    // Electron 打包必然带上的产物，比名字可靠，也不会误伤 shell 脚本（下面仍要求
    // 目标本身是 ELF）。
    if sibling_exists(guest_path, b"chrome_100_percent.pak")
        || sibling_exists(guest_path, b"resources/app.asar")
    {
        if is_elf(guest_path) {
            return true;
        }
        exec_log(&[b"skip", b"chromium", b"pak-but-not-elf", guest_path]);
    }
    false
}

/// Chromium 系：每一次 exec 都必须带 `--no-sandbox`。
///
/// 为什么：这些发行版带一个 setuid 的 `chrome-sandbox` 辅助程序，启动时先检查
/// 它是不是 root:root + 4755；不是就直接 FATAL 自杀（SIGTRAP）。husk 的容器里
/// 没有 setuid 语义，这个检查永远过不了，于是所有 Chromium/Electron 应用
/// 一启动就 `Trace/breakpoint trap`。
///
/// 不能只给主进程加：真机 Electron 33.2.0 实测，主进程带 `--no-sandbox` 后
/// `--version` 正常，但创建 BrowserWindow 时 network service 子进程仍会崩溃并
/// 触发 SIGTRAP。Chromium 的 utility/zygote 路径未必把全局开关完整复制给
/// `/proc/self/exe` 的 re-exec，因此这里对主/子进程都做幂等补齐。
unsafe fn chromium(argv: *const *const CChar, guest_path: &[u8]) -> ExecArgs {
    let Some(n) = argv_len(argv) else {
        return ExecArgs::none();
    };
    if !chromium_like(guest_path) {
        return ExecArgs::none();
    }
    let mut extra: [&[u8]; 6] = [b""; 6];
    let mut extra_len = 0usize;
    if !argv_has(argv, n, NO_SANDBOX) {
        extra[extra_len] = NO_SANDBOX;
        extra_len += 1;
    }
    if !argv_has(argv, n, IN_PROCESS_GPU) {
        extra[extra_len] = IN_PROCESS_GPU;
        extra_len += 1;
    }
    if argv_find_prefix(argv, n, PASSWORD_STORE_PREFIX).is_none() {
        extra[extra_len] = PASSWORD_STORE_BASIC;
        extra_len += 1;
    }
    // The only display backend on this device is Wayland. Electron's default
    // Ozone choice tries X11/GLX first, where EGL initialization fails. Respect
    // an explicit --ozone-platform=..., otherwise choose Wayland.
    if argv_find_prefix(argv, n, OZONE_PLATFORM_PREFIX).is_none() {
        extra[extra_len] = OZONE_WAYLAND;
        extra_len += 1;
    }
    // This Mesa/ANGLE combination has no usable Chromium EGL config. A plain
    // launch without --disable-gpu can exit before the workbench is interactive.
    // Keep hardware experiments available by respecting --disable-gpu/--use-gl.
    if !argv_has(argv, n, DISABLE_GPU) && argv_find_prefix(argv, n, USE_GL_PREFIX).is_none() {
        extra[extra_len] = DISABLE_GPU;
        extra_len += 1;
    }

    // --enable-features may already carry app-specific features. Merge our token
    // into the last occurrence instead of adding a duplicate switch (duplicates
    // are ambiguous: depending on the Chromium version, one of them wins).
    let mut replace_at = usize::MAX;
    let mut replace_buf = [0u8; PATH_MAX];
    let mut replace_len = 0usize;
    if argv_has_csv_token(argv, n, DISABLE_FEATURES_PREFIX, NETWORK_IN_PROCESS_FEATURE) {
        exec_log(&[
            b"skip",
            b"chromium",
            b"network-in-process-disabled",
            guest_path,
        ]);
    } else if let Some((idx, value)) = argv_find_prefix(argv, n, ENABLE_FEATURES_PREFIX) {
        let feature_value = &value[ENABLE_FEATURES_PREFIX.len()..];
        if !csv_has_token(feature_value, NETWORK_IN_PROCESS_FEATURE) {
            let prefix = ENABLE_FEATURES_PREFIX.len();
            let need = prefix + feature_value.len() + 1 + NETWORK_IN_PROCESS_FEATURE.len();
            if need < replace_buf.len() {
                replace_buf[..prefix].copy_from_slice(ENABLE_FEATURES_PREFIX);
                replace_buf[prefix..prefix + feature_value.len()].copy_from_slice(feature_value);
                replace_buf[prefix + feature_value.len()] = b',';
                let tail = prefix + feature_value.len() + 1;
                replace_buf[tail..tail + NETWORK_IN_PROCESS_FEATURE.len()]
                    .copy_from_slice(NETWORK_IN_PROCESS_FEATURE);
                replace_at = idx;
                replace_len = need;
            }
        }
    } else {
        extra[extra_len] = NETWORK_IN_PROCESS;
        extra_len += 1;
    }

    if extra_len == 0 && replace_at == usize::MAX {
        exec_log(&[b"skip", b"chromium", b"already-configured", guest_path]);
        return ExecArgs::none();
    }

    let out = if replace_at == usize::MAX {
        prepend(argv, n, &extra[..extra_len])
    } else {
        rewrite(
            argv,
            n,
            &extra[..extra_len],
            replace_at,
            &replace_buf[..replace_len],
        )
    };
    if out.ptrs.is_null() {
        exec_log(&[b"skip", b"chromium", b"alloc-failed", guest_path]);
    } else {
        exec_log(&[
            b"inject",
            b"chromium",
            b"--no-sandbox,--in-process-gpu,--password-store=basic,--ozone-platform=wayland,--disable-gpu",
            guest_path,
        ]);
    }
    out
}

/// 统一入口：`guest_path` 是这次 exec 要跑的 guest 绝对路径。
///
/// 返回值必须绑定到一个局部变量（它持有分配的内存），调用方用
/// [`ExecArgs::as_ptr`] 取真正的指针。
pub unsafe fn ensure_args(
    rfd: CInt,
    guest_path: &[u8],
    argv: *const *const CChar,
    envp: *const *const CChar,
) -> ExecArgs {
    if argv.is_null() {
        return ExecArgs::none();
    }
    if policy_off() {
        // 整层被关掉时也留一条：bisect 的时候最想知道的就是"到底关没关"。
        exec_log(&[b"off", b"env", b"NR_EXEC_POLICY_OFF", guest_path]);
        return ExecArgs::none();
    }
    if guest_path == FIREFOX_BIN || guest_path == FIREFOX_BIN_REAL {
        return firefox(argv);
    }
    // VS Code's `code` launcher reuses the Electron binary as Node
    // (`ELECTRON_RUN_AS_NODE=1`) for its CLI and helper processes. In that mode
    // Chromium switches are ordinary Node options; injecting them makes
    // `code --version` fail with "bad option: --no-sandbox".
    let run_as_node = matches!(
        crate::env_lookup_list(envp, b"ELECTRON_RUN_AS_NODE"),
        Some(v) if v == b"1" || v == b"true" || v == b"yes" || v == b"on"
    );
    // ELECTRON_RUN_AS_NODE is inherited by ordinary child processes too.
    // Skip only when the exec target itself is a Chromium-family ELF; logging
    // every `cat`, `git`, or `bwrap` as a Chromium skip hid the real ambiguity.
    if run_as_node && chromium_like(guest_path) {
        exec_log(&[b"skip", b"chromium", b"electron-run-as-node", guest_path]);
        return ExecArgs::none();
    }
    let direct = chromium(argv, guest_path);
    if !direct.ptrs.is_null() {
        return direct;
    }
    // The caller may have named a symlink such as `/usr/bin/claude-desktop`.
    // The real Chromium/Electron ELF is then in the target directory, so a
    // directory/sandbox or basename check on the link path alone is wrong.
    let mut resolved = [0u8; PATH_MAX];
    if let Some(n) = crate::exec_policy_resolved_path(rfd, guest_path, &mut resolved) {
        if n != guest_path.len() || &resolved[..n] != guest_path {
            if run_as_node && chromium_like(&resolved[..n]) {
                exec_log(&[
                    b"skip",
                    b"chromium",
                    b"electron-run-as-node",
                    &resolved[..n],
                ]);
                return ExecArgs::none();
            }
            let resolved_args = chromium(argv, &resolved[..n]);
            if !resolved_args.ptrs.is_null() {
                return resolved_args;
            }
        }
    }
    ExecArgs::none()
}
