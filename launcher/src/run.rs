//! Starting a step: on Windows the program itself; on Linux through Proton, in a closed sandbox when bubblewrap is
//! there (no network, no view of the home folder except the game, the package and Proton), in gamescope when it is
//! there, and in a systemd scope of its own so that Stop ends every process of it.

use crate::fit;
use crate::layers::{Ctx, Step, Via};
use crate::system::{self, Os, Vendor};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub struct Started {
    pub child: Child,
    /// The systemd scope the run is in (Linux), for Stop.
    pub unit: Option<String>,
    /// Where a headless step under Proton writes its program's exit code (see `linux_command`).
    pub rc_file: Option<PathBuf>,
}

impl Started {
    /// The step's own exit code: from its file when it has one (gamescope's code is not the program's), else the
    /// code of what was started.
    pub fn code(&self, status: std::process::ExitStatus) -> Option<i32> {
        if let Some(f) = &self.rc_file {
            if let Some(c) = std::fs::read_to_string(f).ok().and_then(|s| s.trim().parse().ok()) {
                return Some(c);
            }
            return Some(-1);
        }
        status.code()
    }
}

fn rc_file(ctx: &Ctx, layer: &str, st: &Step) -> Option<PathBuf> {
    (ctx.linux() && st.headless && !matches!(st.via, Via::Script)).then(|| ctx.data(layer).join("step-rc.txt"))
}

fn has_user_bus() -> bool {
    std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some()
        || std::env::var_os("XDG_RUNTIME_DIR").is_some_and(|d| Path::new(&d).join("bus").exists())
}

pub fn start(ctx: &Ctx, layer: &str, st: &Step, log: &Path) -> Result<Started, String> {
    let out = std::fs::File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    let (mut cmd, unit) = match ctx.os {
        Os::Windows => (windows_command(ctx, layer, st)?, None),
        Os::Linux => linux_command(ctx, layer, st)?,
    };
    if st.window && ctx.os == Os::Windows {
        // its own window is its keyboard and screen; the log says where to look
        use std::io::Write;
        let _ = writeln!(&out, "This build runs in a window of its own: look there.");
    } else {
        cmd.stdin(Stdio::null()).stdout(Stdio::from(out)).stderr(Stdio::from(err));
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let rc_file = rc_file(ctx, layer, st);
    if let Some(f) = &rc_file {
        let _ = std::fs::remove_file(f);
    }
    let child = cmd.spawn().map_err(|e| format!("could not start {}: {e}", st.exe.display()))?;
    // Windows: a game held to some of the processors (THIS PC, by hand); what it starts inherits it. Not a build:
    // that has its own number of jobs.
    #[cfg(windows)]
    if let (Some(cpus), false) = (&ctx.cpus, matches!(st.via, Via::Script)) {
        system::hold_to(&child, cpus);
    }
    Ok(Started { child, unit, rc_file })
}

/// The command line a step would be started with on Linux (for `Play --print`).
pub fn describe(ctx: &Ctx, layer: &str, st: &Step) -> Result<Command, String> {
    linux_command(ctx, layer, st).map(|(cmd, _)| cmd)
}

pub fn stop(s: &mut Started) {
    if let Some(unit) = &s.unit {
        let _ = Command::new("systemctl").args(["--user", "stop", &format!("{unit}.scope")]).status();
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ =
            Command::new("taskkill").args(["/T", "/F", "/PID", &s.child.id().to_string()]).creation_flags(0x0800_0000).status();
    }
    #[cfg(unix)]
    {
        let _ = Command::new("kill").args(["-TERM", "--", &format!("-{}", s.child.id())]).status();
    }
    let _ = s.child.kill();
}

fn windows_command(ctx: &Ctx, layer: &str, st: &Step) -> Result<Command, String> {
    let mut cmd = Command::new(&st.exe);
    cmd.args(&st.args).current_dir(&st.cwd);
    // Each layer's own AppData: their settings, logs and caches do not meet (several are VIctory forks that would
    // all use %LOCALAPPDATA%\victory). A build keeps the PC's own: its sources and build output are shared.
    // An install of the player's own keeps the PC's too: it is started as it always was.
    if !matches!(st.via, Via::Script) && !crate::installs::is(layer) {
        let appdata = ctx.data(layer).join("appdata");
        std::fs::create_dir_all(&appdata).map_err(|e| e.to_string())?;
        cmd.env("LOCALAPPDATA", &appdata);
    }
    for (k, v) in &st.env {
        if k != "WINEDLLOVERRIDES" {
            cmd.env(k, v);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // no console window; a new one for a step that asks
        cmd.creation_flags(if st.window { 0x0000_0010 } else { 0x0800_0000 });
    }
    Ok(cmd)
}

fn linux_command(ctx: &Ctx, layer: &str, st: &Step) -> Result<(Command, Option<String>), String> {
    if let Via::Script = st.via {
        let mut cmd = Command::new(&st.exe);
        cmd.args(&st.args).current_dir(&st.cwd).envs(st.env.iter().cloned());
        return Ok((cmd, None));
    }
    if let Via::Native = st.via {
        // in a scope of its own, so that Stop ends the game it started too
        let mut line: Vec<String> = Vec::new();
        let unit =
            (system::which("systemd-run").is_some() && has_user_bus()).then(|| format!("play-{layer}-{}", std::process::id()));
        if let Some(u) = &unit {
            line.extend(
                ["systemd-run", "--user", "--scope", "--quiet", "--collect", "--unit", u.as_str(), "--"].map(String::from),
            );
        }
        line.push(st.exe.display().to_string());
        line.extend(st.args.iter().cloned());
        let mut cmd = Command::new(&line[0]);
        cmd.args(&line[1..]).current_dir(&st.cwd).envs(st.env.iter().cloned());
        return Ok((cmd, unit));
    }
    let proton = ctx
        .proton
        .as_ref()
        .ok_or("No Proton found. Install Proton Experimental in Steam (Library, then Tools), or name a Proton folder in data/play.cfg (proton=...).")?;
    let data = ctx.data(layer);
    let prefix = data.join("prefix");
    let cache = data.join("shadercache");
    for d in [&prefix, &cache.join("nvidia"), &cache.join("vkd3d")] {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let mut env: Vec<(String, String)> = vec![
        ("STEAM_COMPAT_CLIENT_INSTALL_PATH".into(), proton.steam_root.display().to_string()),
        ("STEAM_COMPAT_DATA_PATH".into(), prefix.display().to_string()),
        ("__GL_SHADER_DISK_CACHE".into(), "1".into()),
        ("__GL_SHADER_DISK_CACHE_PATH".into(), cache.join("nvidia").display().to_string()),
        ("__GL_SHADER_DISK_CACHE_SIZE".into(), "4294967295".into()),
        ("__GL_SHADER_DISK_CACHE_SKIP_CLEANUP".into(), "1".into()),
        ("VKD3D_SHADER_CACHE_PATH".into(), cache.join("vkd3d").display().to_string()),
    ];
    if ctx.gpu.vendor == Vendor::Nvidia {
        // NVIDIA's API, which Windows has (DLSS needs it), and two settings without which an NVIDIA card hung
        // within minutes under Proton (VIctory-NVIDIA's docs/linux-proton.md)
        env.push(("PROTON_ENABLE_NVAPI".into(), "1".into()));
        env.push(("VKD3D_DISABLE_EXTENSIONS".into(), "VK_NV_raw_access_chains".into()));
        env.push(("VKD3D_CONFIG".into(), "no_descriptor_heap".into()));
    }
    env.extend(st.env.iter().cloned());
    // Held to some of the processors (THIS PC, by hand): Wine tells the program of as many processors as it is given
    // (Proton's WINE_CPU_TOPOLOGY: the count, then the system's numbers), so the program makes that many worker
    // threads; taskset, in front of the whole line below, keeps every process of the start on them.
    if let Some(cpus) = &ctx.cpus {
        env.push(("WINE_CPU_TOPOLOGY".into(), fit::wine_topology(cpus)));
    }

    let proton_script = proton.dir.join("proton");
    let mut program: Vec<String> = vec!["python3".into()];
    program.extend([proton_script.display().to_string(), "run".into(), st.exe.display().to_string()]);
    program.extend(st.args.iter().cloned());
    // A step with no window (a shader build): when its program has ended, end what Wine left of it (a winedevice.exe
    // that stayed kept gamescope waiting for hours) and keep the program's exit code, which gamescope does not pass
    // on (its headless mode ends with a crash).
    if let Some(rc) = rc_file(ctx, layer, st) {
        let ws = ["files/bin/wineserver", "dist/bin/wineserver"].iter().map(|x| proton.dir.join(x)).find(|x| x.is_file());
        env.push(("WINEPREFIX".into(), prefix.join("pfx").display().to_string()));
        env.push(("PLAY_RC".into(), rc.display().to_string()));
        env.push(("PLAY_WINESERVER".into(), ws.map(|x| x.display().to_string()).unwrap_or_else(|| "true".into())));
        let script = r#""$@"; rc=$?; "$PLAY_WINESERVER" -k 2>/dev/null; echo "$rc" > "$PLAY_RC"; exit "$rc""#;
        let mut wrapped: Vec<String> = vec!["sh".into(), "-c".into(), script.into(), "play-step".into()];
        wrapped.append(&mut program);
        program = wrapped;
    }

    let gamescope = if ctx.gamescope { system::which("gamescope") } else { None };
    let front: Vec<String> = match (&gamescope, st.headless) {
        (Some(g), true) => vec![
            g.display().to_string(),
            "--backend".into(),
            "headless".into(),
            "-W".into(),
            "1280".into(),
            "-H".into(),
            "720".into(),
            "--".into(),
        ],
        (Some(g), false) => {
            vec![g.display().to_string(), "-W".into(), "1920".into(), "-H".into(), "1080".into(), "-f".into(), "--".into()]
        }
        (None, _) => vec![],
    };

    let mut line: Vec<String> = Vec::new();
    if let (Some(cpus), Some(taskset)) = (&ctx.cpus, system::which("taskset")) {
        line.extend([taskset.display().to_string(), "-c".into(), fit::ranges(cpus)]);
    }
    let unit = (system::which("systemd-run").is_some() && has_user_bus()).then(|| format!("play-{layer}-{}", std::process::id()));
    if let Some(u) = &unit {
        line.extend(["systemd-run", "--user", "--scope", "--quiet", "--collect", "--unit", u.as_str()].map(String::from));
        line.push("--".into());
    }
    let bwrap = if ctx.sandbox { system::which("bwrap") } else { None };
    if let Some(bw) = bwrap {
        line.push(bw.display().to_string());
        line.extend(sandbox_args(ctx, layer, st, &proton.dir, &proton.steam_root, &cache, gamescope.is_some(), &env)?);
        line.extend(front);
        line.extend(program);
        let mut cmd = Command::new(&line[0]);
        cmd.args(&line[1..]);
        Ok((cmd, unit))
    } else {
        line.extend(front);
        line.extend(program);
        let mut cmd = Command::new(&line[0]);
        cmd.args(&line[1..]).current_dir(&st.cwd).envs(env);
        Ok((cmd, unit))
    }
}

#[allow(clippy::too_many_arguments)]
fn sandbox_args(
    ctx: &Ctx,
    layer: &str,
    st: &Step,
    proton_dir: &Path,
    steam_root: &Path,
    cache: &Path,
    gamescope: bool,
    env: &[(String, String)],
) -> Result<Vec<String>, String> {
    let home = system::home();
    let uid = std::env::var("UID")
        .ok()
        .or_else(|| system::output(Command::new("id").arg("-u")).map(|s| s.trim().to_string()))
        .unwrap_or_else(|| "1000".into());
    let rundir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| format!("/run/user/{uid}"));
    let p = |x: &Path| x.display().to_string();
    let mut a: Vec<String> = Vec::new();
    let mut push = |v: &[&str]| a.extend(v.iter().map(|s| s.to_string()));
    push(&[
        "--die-with-parent",
        "--new-session",
        "--unshare-net",
        "--unshare-pid",
        "--unshare-ipc",
        "--unshare-uts",
        "--unshare-cgroup-try",
        "--clearenv",
    ]);
    push(&["--ro-bind", "/usr", "/usr"]);
    for d in ["/bin", "/sbin", "/lib", "/lib32", "/lib64", "/opt"] {
        push(&["--ro-bind-try", d, d]);
    }
    push(&["--ro-bind", "/etc", "/etc", "--ro-bind", "/sys", "/sys", "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
    push(&["--tmpfs", "/run", "--dir", &rundir, "--chmod", "0700", &rundir]);
    if home.is_dir() {
        push(&["--tmpfs", &p(&home)]);
    }
    push(&["--ro-bind", &p(&ctx.game_dir), &p(&ctx.game_dir)]);
    push(&["--ro-bind", &p(&ctx.layers()), &p(&ctx.layers())]);
    push(&["--ro-bind-try", &p(&ctx.nvidia()), &p(&ctx.nvidia())]);
    let data = ctx.data(layer);
    push(&["--bind", &p(&data), &p(&data)]);
    if let Some(shared) = shared_data(layer).map(|s| ctx.data(s)) {
        std::fs::create_dir_all(&shared).map_err(|e| e.to_string())?;
        push(&["--bind", &p(&shared), &p(&shared)]);
    }
    // the mods write their settings and logs beside themselves, and so does VISE, beside the build's program
    let mods = crate::mods::dir(&ctx.root);
    if !ctx.cnf.mods_off.contains(shared_data(layer).unwrap_or(layer)) {
        push(&["--bind-try", &p(&mods), &p(&mods)]);
    }
    if crate::mods::vise_on(&st.cwd) {
        push(&["--bind", &p(&st.cwd), &p(&st.cwd)]);
    }
    // Proton read-only; the lock file it writes, writable (a copy of ours in the layer's cache)
    let lock = proton_dir.join("dist.lock");
    if lock.is_file() {
        let ours = cache.join("dist.lock");
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(&ours);
        push(&["--ro-bind", &p(proton_dir), &p(proton_dir), "--bind", &p(&ours), &p(&lock)]);
    } else {
        push(&["--bind", &p(proton_dir), &p(proton_dir)]);
    }
    for d in ["legacycompat", "linux64", "ubuntu12_32", "ubuntu12_64"] {
        let x = steam_root.join(d);
        push(&["--ro-bind-try", &p(&x), &p(&x)]);
    }
    push(&["--chdir", &p(&st.cwd)]);
    let user = std::env::var("USER").unwrap_or_else(|_| "user".into());
    push(&["--setenv", "HOME", &p(&home), "--setenv", "USER", &user, "--setenv", "LOGNAME", &user]);
    push(&["--setenv", "PATH", "/usr/local/bin:/usr/bin:/bin:/usr/games"]);
    let lang = std::env::var("LANG").unwrap_or_else(|_| "C.UTF-8".into());
    push(&["--setenv", "LANG", &lang, "--setenv", "XDG_RUNTIME_DIR", &rundir]);
    // The sandbox has no udev: SDL watches /dev/input itself, so pads plugged in later are found
    push(&["--setenv", "SDL_JOYSTICK_DISABLE_UDEV", "1"]);
    for (k, v) in env {
        push(&["--setenv", k, v]);
    }
    // A PlayStation controller as it is, not as the Xbox controller Wine makes of it: the layers read it themselves
    // then (adaptive triggers, light bar, touchpad). Only the ones connected now: a device that comes later is not in
    // this sandbox, so a controller has to be connected before Play, and one that is not listed stays as it was.
    #[cfg(target_os = "linux")]
    let pads = crate::touchpad::pads();
    #[cfg(target_os = "linux")]
    if !pads.is_empty() {
        for (dev, _) in &pads {
            push(&["--dev-bind-try", &p(dev), &p(dev)]);
        }
        push(&[
            "--setenv",
            "PROTON_ENABLE_HIDRAW",
            &crate::touchpad::hidraw_list(&pads.iter().map(|(_, id)| *id).collect::<Vec<_>>()),
        ]);
    }
    for dev in [
        "/dev/nvidiactl",
        "/dev/nvidia0",
        "/dev/nvidia1",
        "/dev/nvidia-uvm",
        "/dev/nvidia-uvm-tools",
        "/dev/nvidia-modeset",
        "/dev/dri",
        "/dev/input",
    ] {
        push(&["--dev-bind-try", dev, dev]);
    }
    // The screen: gamescope draws on Wayland (or X11); without it Wine draws on X11. A step with no window still
    // needs a screen when there is no gamescope to give it a headless one (Wine does not start a program without).
    if !st.headless || !gamescope {
        if let Ok(w) = std::env::var("WAYLAND_DISPLAY") {
            let sock = Path::new(&rundir).join(&w);
            if sock.exists() {
                push(&["--ro-bind", &p(&sock), &p(&sock), "--setenv", "WAYLAND_DISPLAY", &w]);
            }
        }
        if let Ok(d) = std::env::var("DISPLAY") {
            let num = d.trim_start_matches(':').split('.').next().unwrap_or("0").to_string();
            let sock = format!("/tmp/.X11-unix/X{num}");
            if Path::new(&sock).exists() && (!gamescope || std::env::var_os("WAYLAND_DISPLAY").is_none()) {
                push(&["--ro-bind", &sock, &sock, "--setenv", "DISPLAY", &format!(":{num}")]);
                if let Ok(x) = std::env::var("XAUTHORITY") {
                    let inside = format!("{rundir}/xauth");
                    push(&["--ro-bind", &x, &inside, "--setenv", "XAUTHORITY", &inside]);
                }
            }
        }
        let pulse = Path::new(&rundir).join("pulse/native");
        if pulse.exists() && !st.headless {
            push(&["--ro-bind", &p(&pulse), &p(&pulse), "--setenv", "PULSE_SERVER", &format!("unix:{}", p(&pulse))]);
        }
    }
    if st.null_sound {
        // ALSA's default device made one that plays nothing; Wine uses it when it finds no PulseAudio
        let rc = data.join("asoundrc-null");
        std::fs::write(&rc, "pcm.!default { type null }\n").map_err(|e| e.to_string())?;
        push(&["--ro-bind", &p(&rc), &p(&home.join(".asoundrc"))]);
    }
    Ok(a)
}

/// Whether a command line is the program `name`: its first word is a path (Windows' or Linux') that ends in it.
fn is_program(cmdline: &[u8], name: &str) -> bool {
    let first = cmdline.split(|b| *b == 0).next().unwrap_or_default();
    let first = String::from_utf8_lossy(first).to_lowercase();
    let name = name.to_lowercase();
    first.rsplit(['/', '\\']).next().is_some_and(|file| file == name)
}

/// For each name, whether a program of that name runs in the systemd scope `unit` (Linux). None when the scope's
/// processes cannot be read (no such scope any more, or no cgroup files): then nothing is known.
pub fn runs_in(unit: &str, names: &[&str]) -> Option<Vec<bool>> {
    let scope = format!("/{unit}.scope");
    // every process whose cgroup is the scope's (or a group inside it)
    let mut there = vec![false; names.len()];
    let mut any = false;
    for entry in std::fs::read_dir("/proc").ok()?.flatten() {
        let dir = entry.path();
        if !entry.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Ok(cgroup) = std::fs::read_to_string(dir.join("cgroup")) else { continue };
        if !cgroup.lines().any(|l| l.ends_with(&scope) || l.contains(&format!("{scope}/"))) {
            continue;
        }
        any = true;
        let Ok(cmdline) = std::fs::read(dir.join("cmdline")) else { continue };
        for (i, name) in names.iter().enumerate() {
            there[i] |= is_program(&cmdline, name);
        }
    }
    any.then_some(there)
}

/// Layers that share a data folder (the release candidate's two consoles keep one save; so do v1.3.0's two).
pub fn shared_data(layer: &str) -> Option<&str> {
    match layer {
        // the release candidate's own
        "cnf-rc-s" | "cnf-rc-x" => Some("cnf-rc"),
        // the release candidate built on Windows
        "cnf-131-s" | "cnf-131-x" => Some("cnf-131"),
        // Leila's two consoles
        "leila-s" | "leila-x" => Some("leila"),
        // a release of larp found after this PlayVice was made (larp.rs): its two consoles
        _ if layer.starts_with("cnf-") => layer.strip_suffix("-s").or_else(|| layer.strip_suffix("-x")),
        _ => None,
    }
}

/// A start in progress elsewhere (Linux): ibex's test runs, the older menu's stock runs, and this launcher's.
pub fn other_game_running() -> Option<String> {
    if !cfg!(unix) || system::which("systemctl").is_none() {
        return None;
    }
    let out = system::output(Command::new("systemctl").args([
        "--user",
        "list-units",
        "victory-game-*.scope",
        "stock-*.scope",
        "play-*.scope",
        "--state=active",
        "--no-legend",
        "--plain",
    ]))?;
    out.lines().next().map(|l| l.split_whitespace().next().unwrap_or("").to_string()).filter(|s| !s.is_empty())
}

pub fn log_path(root: &Path, layer: &str) -> PathBuf {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    root.join("data").join("logs").join(format!("{layer}-{secs}.log"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_is_known_by_the_first_word_of_its_command_line() {
        let line = |parts: &[&str]| parts.join("\0").into_bytes();
        assert!(is_program(
            &line(&["Z:\\home\\p\\layers\\cnf-rc\\bin\\larp-linux.exe", "run", "Z:\\game.exe"]),
            "larp-linux.exe"
        ));
        assert!(is_program(&line(&["/usr/games/gamescope", "-W", "1920", "--", "python3"]), "gamescope"));
        assert!(is_program(&line(&["C:\\x\\Leila.EXE"]), "leila.exe"));
        // not what only names it further on, nor a longer name that ends the same
        assert!(!is_program(&line(&["cmd.exe", "/c", "Z:\\logs\\start-leila-s.cmd"]), "leila.exe"));
        assert!(!is_program(&line(&["gamescopereaper", "--", "python3"]), "gamescope"));
        assert!(!is_program(&line(&["python3", "proton", "run", "larp-linux.exe"]), "larp-linux.exe"));
        assert!(!is_program(b"", "gamescope"));
        // a scope that is not there: nothing is known
        assert_eq!(runs_in("play-no-such-scope-0", &["gamescope"]), None);
    }

    /// On a PC with systemd's user session: a real scope, and what runs in it.
    #[test]
    fn the_programs_of_a_scope_are_seen_while_they_run() {
        if !cfg!(target_os = "linux") || system::which("systemd-run").is_none() || !has_user_bus() {
            return;
        }
        let unit = format!("playvice-test-{}", std::process::id());
        let Ok(mut child) = Command::new("systemd-run")
            .args(["--user", "--scope", "--quiet", "--collect", "--unit", &unit, "--", "sleep", "30"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };
        let mut seen = None;
        for _ in 0..40 {
            seen = runs_in(&unit, &["sleep", "gamescope"]);
            if seen.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = child.kill();
        let _ = child.wait();
        // no user session that takes scopes (a build machine): nothing to see here
        let Some(seen) = seen else { return };
        assert_eq!(seen, [true, false]);
        for _ in 0..40 {
            if runs_in(&unit, &["sleep"]).is_none() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("the scope's program was still seen after it had ended");
    }
}
