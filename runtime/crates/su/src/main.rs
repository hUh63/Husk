//! husk-su — the guest's own `su` / `runuser`.
//!
//! A container needs `su`: it is how a root-owned script becomes the container
//! user, and it is what LinuxHub 2.0 calls (`su - <user> -c …`) in three
//! places while initialising. util-linux' su is dynamically linked, so it does
//! pass through the shim — but it cannot switch identity here. Measured on the
//! 2.0 tree (2026-11-24):
//!
//!     runuser: cannot set groups: Operation not permitted
//!     su: System error                          (PAM_SYSTEM_ERR)
//!
//! The first is `initgroups()` inside libc: it calls setgroups() without going
//! through the GOT, so the interposer never sees it and the real syscall is
//! refused by the kernel (the process is uid 10512 and has no CAP_SETGID). The
//! second is PAM; the failing module is not isolated yet.
//!
//! Neither matters for this runtime, because identity here is a *fiction* the
//! shim maintains: NR_FAKE_UID / NR_FAKE_GID seed it, and every observer
//! (getuid, getgid, getgroups, stat, /proc) answers in terms of it. So `su`
//! needs no privilege at all — it only has to pick the target account, set the
//! contract variables and exec the shell. That is this program.
//!
//! What it deliberately does not do:
//!
//!   * password authentication. Switching from a non-root identity is refused:
//!     inside this runtime the caller either is root (uid 0 as the shim reports
//!     it) or is the target user already.
//!   * PAM. There is no session manager to configure, and the container user is
//!     not a system account.
//!   * `-w/--whitelist-environment`, `--pty`, `-P/--pty` and `--session-command`
//!     (unknown options are an error, never silently ignored).

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_uint};
use std::path::Path;

extern "C" {
    fn execve(path: *const c_char, argv: *const *const c_char, envp: *const *const c_char)
        -> c_int;
    fn getuid() -> c_uint;
    fn chdir(path: *const c_char) -> c_int;
}

const DEFAULT_PATH: &str = "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";
const EXIT_USAGE: c_int = 2;

struct PasswdEntry {
    name: String,
    uid: u32,
    gid: u32,
    home: String,
    shell: String,
}

struct Opts {
    login: bool,
    preserve: bool,
    user: Option<String>,
    command: Option<String>,
    shell: Option<String>,
    group: Option<String>,
    argv: Vec<String>,
    /// sudo 的 `-s`: run the shell instead of a command word list.
    runshell: bool,
    /// sudo 的 `-l`: print the (trivial) policy and exit.
    list: bool,
    /// sudo 允许 `VAR=value cmd`，这些赋值只进目标命令的环境。
    envset: Vec<(String, String)>,
    /// sudo 的 `-v` / `-k` / `-K`：这套容器没有密码、也没有时间戳，校验必然成功，
    /// 单独出现时只该安静退出 0。之前没有这个分支，脚本里的 `sudo -v` 会掉进
    /// 「没给命令」的 usage 分支，安装器就把管理员验证判成失败。
    validate: bool,
    prog: String,
}

fn usage(prog: &str) -> ! {
    eprintln!(
        "usage: {prog} [ -l | - ] [ -c COMMAND ] [ -s SHELL ] [ -p ] [ -g GROUP ] [ user [argument...] ]\n\
         \n\
         {prog} [ -l ] [ -c COMMAND ] [ -s SHELL ] [-u] USER ...\n\
         \n\
         Switch the container identity and run a shell, without PAM or setuid:\n\
           -l, --login                 start a login shell in the target's home\n\
           -c, --command COMMAND       pass COMMAND to the shell with -c\n\
           -s, --shell SHELL           run SHELL instead of the account's\n\
           -p, -m, --preserve-environment\n\
                                       keep the caller's environment\n\
           -g, --group GROUP           use GROUP as the primary group\n\
           -u USER                     runuser spelling of the user argument\n\
           -, --                       end of options / login, as in util-linux\n\
           -h, --help                  this text\n\
           -V, --version               print the version\n\
         \n\
         Called as `sudo` (or with HUSK_SUDO=1) it takes sudo's spelling instead:\n\
           {prog} [-EHnS] [-u USER] command [argument...]\n\
           {prog} -i | -s [command]"
    );
    std::process::exit(EXIT_USAGE);
}

fn parse(prog: String) -> Opts {
    let mut o = Opts {
        login: false,
        preserve: false,
        user: None,
        command: None,
        shell: None,
        group: None,
        argv: Vec::new(),
        runshell: false,
        list: false,
        envset: Vec::new(),
        validate: false,
        prog,
    };
    let mut it = std::env::args().skip(1).peekable();
    let mut end_of_opts = false;
    while let Some(a) = it.next() {
        if !end_of_opts && !a.starts_with('-') {
            // positional: first is the user, the rest is the command
            if o.user.is_none() {
                o.user = Some(a);
            } else {
                o.argv.push(a);
            }
            continue;
        }
        match a.as_str() {
            "--" => end_of_opts = true,
            // util-linux spells "login shell" as a bare "-"
            "-" if !end_of_opts && o.user.is_none() && o.command.is_none() => o.login = true,
            "-l" | "--login" => o.login = true,
            "-p" | "-m" | "--preserve-environment" => o.preserve = true,
            "-c" | "--command" | "--session-command" => match it.next() {
                Some(v) => o.command = Some(v),
                None => die(&o.prog, "option requires an argument: --command"),
            },
            "-s" | "--shell" => match it.next() {
                Some(v) => o.shell = Some(v),
                None => die(&o.prog, "option requires an argument: --shell"),
            },
            "-g" | "--group" => match it.next() {
                Some(v) => o.group = Some(v),
                None => die(&o.prog, "option requires an argument: --group"),
            },
            "-u" | "--user" => match it.next() {
                Some(v) => o.user = Some(v),
                None => die(&o.prog, "option requires an argument: --user"),
            },
            "-h" | "--help" => usage(&o.prog),
            "-V" | "--version" => {
                println!("husk-su {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            _ if a.starts_with("--command=") => {
                o.command = Some(a["--command=".len()..].to_string())
            }
            _ if a.starts_with("--shell=") => o.shell = Some(a["--shell=".len()..].to_string()),
            _ if a.starts_with("--group=") => o.group = Some(a["--group=".len()..].to_string()),
            "-" => {}
            other => die(&o.prog, &format!("unrecognized option: {other}")),
        }
    }
    o
}

fn sudo_usage(prog: &str) -> ! {
    eprintln!(
        "usage: {prog} [-EHnS] [-u user] command [arg ...]\n       \
         {prog} -i | -s [command]"
    );
    std::process::exit(1);
}

/// sudo 的参数表。
///
/// sudo 在这棵树里不是"提权"，而是一个前端：它要的东西（拿到 root 身份、按
/// 原样执行命令、保留环境、开登录 shell）husk-su 全都能做，真正卡住的只有它
/// 自己的 setuid 自检——`sudo: effective uid is not 0, is /usr/bin/sudo on a
/// file system with the 'nosuid' option set`。桌面里所有"要管理员"的按钮、
/// apt 前端、第三方脚本都硬编码 sudo，所以这条路必须通，接在 husk-su 上
/// 是唯一不要内核配合的做法。
///
/// 解析规则按 sudo 的语义，不是 su 的：
///   * 位置参数一律是命令，不是用户名（用户只来自 -u/--user）；
///   * `VAR=value` 在命令前是环境赋值，不进 argv；
///   * 短选项可连写（`-Eu root`、`-Hn`）；
///   * `-i` 开登录 shell，`-s` 开当前 shell，`-l` 列策略，`-v/-k/-K` 无操作。
fn parse_sudo(prog: String) -> Opts {
    let mut o = Opts {
        login: false,
        // sudo 默认保留调用者的环境（-i 才清）。su 的默认正好相反。
        preserve: true,
        user: None,
        command: None,
        shell: None,
        group: None,
        argv: Vec::new(),
        runshell: false,
        list: false,
        envset: Vec::new(),
        validate: false,
        prog,
    };
    let mut it = std::env::args().skip(1).peekable();
    // sudo 的选项必须写在命令前面：第一个非选项词之后全是命令参数，
    // 所以 `sudo sh -c '…'` 里的 -c 属于 sh，不是 sudo 的。
    let mut end_of_opts = false;
    while let Some(a) = it.next() {
        if end_of_opts {
            o.argv.push(a);
            continue;
        }
        if a == "--" {
            for rest in it.by_ref() {
                o.argv.push(rest);
            }
            break;
        }
        if a.starts_with("--") {
            let (name, val) = match a.find('=') {
                Some(i) => (a[..i].to_string(), Some(a[i + 1..].to_string())),
                None => (a.clone(), None),
            };
            match name.as_str() {
                "--login" => o.login = true,
                "--shell" => o.runshell = true,
                "--preserve-env" => o.preserve = true,
                "--list" => o.list = true,
                "--validate" | "--reset-timestamp" | "--remove-timestamp" => o.validate = true,
                "--non-interactive" | "--stdin" | "--set-home" | "--reset-timestamp"
                | "--remove-timestamp" | "--askpass" | "--background" | "--close-from"
                | "--other-user" => {}
                "--user" | "--group" => {
                    let v = match val {
                        Some(v) => v,
                        None => match it.next() {
                            Some(v) => v,
                            None => die(&o.prog, &format!("option requires an argument: {name}")),
                        },
                    };
                    if name == "--user" {
                        o.user = Some(v);
                    } else {
                        o.group = Some(v);
                    }
                }
                "--version" => {
                    println!("Sudo version 1.9.15p5 (husk-su)");
                    std::process::exit(0);
                }
                "--help" => sudo_usage(&o.prog),
                // --preserve-env=PATH,FOO 也走这里
                other if other.starts_with("--preserve-env") => o.preserve = true,
                other => die(&o.prog, &format!("unrecognized option: {other}")),
            }
            continue;
        }
        if a.starts_with('-') && a != "-" {
            let cs: Vec<char> = a.chars().skip(1).collect();
            let mut i = 0;
            while i < cs.len() {
                let c = cs[i];
                match c {
                    'E' => o.preserve = true,
                    'i' => o.login = true,
                    's' => o.runshell = true,
                    'l' => o.list = true,
                    // 无参数的开关：-H 把 HOME 指向目标账号（我们本来就设），
                    // -n/-S 只影响密码提示，本来就没有；-b/-A/-P/-N 无意义。
                    'H' | 'n' | 'S' | 'b' | 'A' | 'P' | 'N' => {}
                    // 没有密码也没有时间戳：validate/reset 一律成功即可。
                    'v' | 'k' | 'K' => o.validate = true,
                    'V' => {
                        println!("Sudo version 1.9.15p5 (husk-su)");
                        std::process::exit(0);
                    }
                    // 带参数的短选项：参数可能是本簇剩余部分，也可能是下一个词。
                    // -c 不是 sudo 的选项，但一堆脚本按 su 的肌肉记忆写
                    // `sudo -s -c '…'`，认了不亏：语义与 su -c 相同。
                    'u' | 'g' | 'p' | 'c' | 'C' | 'r' | 't' | 'T' | 'U' | 'D' => {
                        let v: String = if i + 1 < cs.len() {
                            cs[i + 1..].iter().collect()
                        } else {
                            match it.next() {
                                Some(v) => v,
                                None => die(&o.prog, &format!("option requires an argument: -{c}")),
                            }
                        };
                        match c {
                            'u' => o.user = Some(v),
                            'g' => o.group = Some(v),
                            'c' => o.command = Some(v),
                            _ => {}
                        }
                        break;
                    }
                    'h' => sudo_usage(&o.prog),
                    other => die(&o.prog, &format!("invalid option: -{other}")),
                }
                i += 1;
            }
            continue;
        }
        // VAR=value 只在命令之前有意义
        if o.argv.is_empty() {
            if let Some(eq) = a.find('=') {
                let (k, v) = (&a[..eq], &a[eq + 1..]);
                let named = !k.is_empty()
                    && k.chars()
                        .next()
                        .map(|c| c.is_ascii_alphabetic() || c == '_')
                        .unwrap_or(false)
                    && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                if named {
                    o.envset.push((k.to_string(), v.to_string()));
                    continue;
                }
            }
        }
        o.argv.push(a);
        end_of_opts = true;
    }
    o
}

fn die(prog: &str, msg: &str) -> ! {
    eprintln!("{prog}: {msg}");
    std::process::exit(EXIT_USAGE);
}

/// 调用者在本域里的账号名（sudo -l 和 SUDO_USER 要用）。
fn whoami_name() -> String {
    let me = unsafe { getuid() };
    accounts()
        .iter()
        .find(|e| e.uid == me)
        .map(|e| e.name.clone())
        .unwrap_or_else(|| me.to_string())
}

fn fail(prog: &str, msg: &str, code: c_int) -> ! {
    eprintln!("{prog}: {msg}");
    std::process::exit(code);
}

fn read_lines(path: &str) -> Vec<String> {
    std::fs::read_to_string(path)
        .map(|s| s.lines().map(|l| l.to_string()).collect())
        .unwrap_or_default()
}

fn accounts() -> Vec<PasswdEntry> {
    let mut out = Vec::new();
    for line in read_lines("/etc/passwd") {
        let f: Vec<&str> = line.split(':').collect();
        if f.len() < 7 || f[0].starts_with('#') {
            continue;
        }
        out.push(PasswdEntry {
            name: f[0].to_string(),
            uid: f[2].parse().unwrap_or(u32::MAX),
            gid: f[3].parse().unwrap_or(u32::MAX),
            home: f[5].to_string(),
            shell: f[6].to_string(),
        });
    }
    out
}

/// Primary group: name, or a bare number (util-linux accepts both).
fn gid_of(group: &str) -> Option<u32> {
    if let Ok(n) = group.parse::<u32>() {
        return Some(n);
    }
    for line in read_lines("/etc/group") {
        let f: Vec<&str> = line.split(':').collect();
        if f.len() >= 3 && f[0] == group {
            return f[2].parse().ok();
        }
    }
    None
}

/// Names a login environment may keep. The session needs the display and bus
/// variables to reach the running compositor (a real `su -` would not hand them
/// over and the caller would have to export them again); everything else is
/// dropped, which is what `su -` means.
fn keeps(name: &str) -> bool {
    name.starts_with("NR_")
        || name == "HUSK_DRM_API"
        || name == "GLIBC_TUNABLES"
        || name == "TERM"
        || name == "COLORTERM"
        || name == "TZ"
        || name.starts_with("LC_")
        || name == "LANG"
        || name == "DISPLAY"
        || name == "WAYLAND_DISPLAY"
        || name == "XDG_RUNTIME_DIR"
        || name == "XDG_SESSION_TYPE"
        || name == "DBUS_SESSION_BUS_ADDRESS"
        || name == "DBUS_SYSTEM_BUS_ADDRESS"
}

fn main() {
    let prog = std::env::args()
        .next()
        .and_then(|p| {
            Path::new(&p)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "husk-su".to_string());
    // 同一个二进制两种拼写：`su` 走 util-linux 的参数表，`sudo` 走 sudo 的。
    // 包装脚本装不了 `exec -a`，所以 HUSK_SUDO=1 也算（见 install-su.sh）。
    let is_sudo = prog == "sudo" || std::env::var_os("HUSK_SUDO").is_some();
    let o = if is_sudo {
        let mut o = parse_sudo(if prog == "sudo" {
            prog.clone()
        } else {
            "sudo".to_string()
        });
        if o.list {
            println!(
                "User {} may run the following commands on this container:\n    (ALL : ALL) ALL",
                whoami_name()
            );
            std::process::exit(0);
        }
        // sudo 的三种形态收敛成 su 的三种：直连命令 / 登录 shell / 当前 shell。
        if o.command.is_none() {
            if o.login || o.runshell {
                if !o.argv.is_empty() {
                    o.command = Some(o.argv.join(" "));
                    o.argv.clear();
                }
            } else if o.argv.is_empty() {
                if o.validate {
                    std::process::exit(0);
                }
                sudo_usage(&o.prog);
            }
        }
        o
    } else {
        parse(prog.clone())
    };
    let want = o.user.clone().unwrap_or_else(|| "root".to_string());
    let all = accounts();
    let entry = match all.iter().find(|e| e.name == want) {
        Some(e) => e,
        None => fail(&prog, &format!("user {want} does not exist"), 1),
    };

    // Who is asking? The shim answers with the *fake* identity, so a session
    // started as a user sees its own uid and a root script sees 0.
    //
    // Switching *to* root is allowed from any account: inside this container
    // root is not a privilege, it is the Android app uid the whole session
    // already runs as, and the shim reports whatever uid the process was
    // started with. Refusing it left a desktop session (uid 1000) with no way
    // to install a package at all - `sudo` cannot work either, because it
    // elevates through the setuid bit and this domain has no setuid root to
    // elevate to (it answers "effective uid is not 0"). Only *lateral*
    // switches stay refused, because those do change whose files you own.
    let me = unsafe { getuid() };
    if me != 0 && entry.uid != 0 && me != entry.uid {
        fail(
            &prog,
            "password authentication is not available inside this container \
             (only root, or the account itself, may switch to a non-root account)",
            1,
        );
    }

    let gid = match &o.group {
        Some(g) => match gid_of(g) {
            Some(v) => v,
            None => fail(&prog, &format!("group {g} does not exist"), 1),
        },
        None => entry.gid,
    };
    let shell = match &o.shell {
        Some(s) => s.clone(),
        None if entry.shell.is_empty() => "/bin/sh".to_string(),
        None => entry.shell.clone(),
    };
    if !Path::new(&shell).is_absolute() {
        fail(&prog, &format!("shell {shell} is not a path"), 1);
    }
    let base = |p: &str| {
        Path::new(p)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| p.to_string())
    };

    // ---- environment -------------------------------------------------------
    let clean = o.login && !o.preserve;
    let mut env: Vec<(String, String)> = std::env::vars_os()
        .filter(|(k, _)| !clean || keeps(&k.to_string_lossy()))
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                v.to_string_lossy().into_owned(),
            )
        })
        .collect();
    let set = |env: &mut Vec<(String, String)>, k: &str, v: &str| {
        if let Some(slot) = env.iter_mut().find(|(n, _)| n == k) {
            slot.1 = v.to_string();
        } else {
            env.push((k.to_string(), v.to_string()));
        }
    };
    let get = |env: &Vec<(String, String)>, k: &str| {
        env.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone())
    };
    set(&mut env, "NR_FAKE_UID", &entry.uid.to_string());
    set(&mut env, "NR_FAKE_GID", &gid.to_string());
    if get(&env, "NR_FAKE_ROOT").is_none() {
        set(&mut env, "NR_FAKE_ROOT", "1");
    }
    set(&mut env, "USER", &entry.name);
    set(&mut env, "LOGNAME", &entry.name);
    set(&mut env, "HOME", &entry.home);
    set(&mut env, "SHELL", &shell);
    if clean || get(&env, "PATH").is_none() {
        set(&mut env, "PATH", DEFAULT_PATH);
    }
    // HUSK_SUDO 只用来识别“这是 sudo 的调用”，不能漏进目标进程：目标里再跑
    // `su -c ...` 时会拿它当 sudo 解析，参数表就错位了。
    env.retain(|(k, _)| k != "HUSK_SUDO");
    if is_sudo {
        // 脚本经常靠 SUDO_USER / SUDO_UID 判断“我是不是已经在特权上下文里”，
        // 少一个就会走错分支（apt 前端、安装器、CI 脚本都这么写）。
        if let Some(c) = all.iter().find(|e| e.uid == me) {
            set(&mut env, "SUDO_USER", &c.name);
            set(&mut env, "SUDO_UID", &c.uid.to_string());
            set(&mut env, "SUDO_GID", &c.gid.to_string());
        }
        let cmdline = match (&o.command, o.argv.is_empty()) {
            (Some(c), _) => c.clone(),
            (None, false) => o.argv.join(" "),
            (None, true) => String::new(),
        };
        set(&mut env, "SUDO_COMMAND", &cmdline);
    }
    for (k, v) in &o.envset {
        set(&mut env, k, v);
    }

    // ---- cwd ---------------------------------------------------------------
    if o.login {
        let home = CString::new(entry.home.clone()).unwrap_or_default();
        if unsafe { chdir(home.as_ptr()) } != 0 {
            eprintln!("{prog}: warning: cannot change directory to {}", entry.home);
        }
    }

    // ---- argv --------------------------------------------------------------
    let argv0 = if o.login {
        format!("-{}", base(&shell))
    } else {
        base(&shell)
    };
    let mut argv: Vec<String> = vec![argv0];
    match (&o.command, o.argv.is_empty()) {
        (Some(cmd), _) => {
            argv.push("-c".to_string());
            argv.push(cmd.clone());
        }
        (None, true) => {}
        // `su user -- prog args`: no shell, straight to exec (as util-linux does).
        (None, false) => {
            argv = o.argv.clone();
        }
    }

    // ---- exec --------------------------------------------------------------
    // execve() is the *interposed* symbol: the call goes through the GOT, so the
    // shim resolves a guest path and re-enters the loader with the right
    // library path and --argv0. Calling execvp or spawning from here would go
    // through libc's private path and land on the host root.
    let prog_path = if o.argv.is_empty() || o.command.is_some() {
        shell.clone()
    } else {
        // command words: resolve through the guest PATH so `su user -- ls` works
        let name = o.argv[0].clone();
        if name.contains('/') {
            name
        } else {
            match get(&env, "PATH").and_then(|p| {
                p.split(':')
                    .map(|d| format!("{}/{}", d.trim_end_matches('/'), name))
                    .find(|c| Path::new(c).is_file())
            }) {
                Some(p) => p,
                None => fail(&prog, &format!("{name}: command not found"), 127),
            }
        }
    };
    let cpath = CString::new(prog_path.clone()).unwrap_or_default();
    let cargv: Vec<CString> = argv
        .iter()
        .map(|a| CString::new(a.as_str()).unwrap_or_default())
        .collect();
    let mut pargv: Vec<*const c_char> = cargv.iter().map(|c| c.as_ptr()).collect();
    pargv.push(std::ptr::null());
    let cenv: Vec<CString> = env
        .iter()
        .map(|(k, v)| CString::new(format!("{k}={v}")).unwrap_or_default())
        .collect();
    let mut penv: Vec<*const c_char> = cenv.iter().map(|c| c.as_ptr()).collect();
    penv.push(std::ptr::null());

    unsafe { execve(cpath.as_ptr(), pargv.as_ptr(), penv.as_ptr()) };

    let err = std::io::Error::last_os_error();
    eprintln!("{prog}: {}: {}", prog_path, err);
    std::process::exit(if err.raw_os_error() == Some(2) {
        127
    } else {
        1
    });
}
