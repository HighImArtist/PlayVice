//! What this computer is: the system, the graphics card, Proton (on Linux) and the tools around it.

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Os {
    Linux,
    Windows,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vendor {
    Nvidia,
    Amd,
    Other,
}

#[derive(Clone, Debug)]
pub struct Gpu {
    pub vendor: Vendor,
    pub name: String,
    /// The card's own memory in MiB, when it could be read.
    pub mem_mib: Option<u64>,
}

pub fn os() -> Os {
    if cfg!(windows) { Os::Windows } else { Os::Linux }
}

/// A command's output, without a console window on Windows.
pub fn output(cmd: &mut Command) -> Option<String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The card games run on: an NVIDIA card before an AMD one, either before anything else.
fn classify(names: &[String]) -> Gpu {
    let find = |key: &dyn Fn(&str) -> bool| names.iter().find(|n| key(&n.to_uppercase())).cloned();
    if let Some(name) = find(&|n| n.contains("NVIDIA") || n.contains("GEFORCE")) {
        return Gpu { vendor: Vendor::Nvidia, name, mem_mib: None };
    }
    if let Some(name) = find(&|n| n.contains("AMD") || n.contains("RADEON")) {
        return Gpu { vendor: Vendor::Amd, name, mem_mib: None };
    }
    Gpu { vendor: Vendor::Other, name: names.first().cloned().unwrap_or_else(|| "no graphics card found".into()), mem_mib: None }
}

pub fn gpu() -> Gpu {
    let mut names: Vec<String> = Vec::new();
    if cfg!(windows) {
        if let Some(s) = output(Command::new("powershell").args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name }",
        ])) {
            names.extend(s.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()));
        }
        let mut gpu = classify(&names);
        gpu.mem_mib = card_mem_windows(&gpu.name);
        return gpu;
    }
    // NVIDIA's own tool: each card's name and memory, as "NVIDIA GeForce RTX 4070, 12282"
    let mut nvidia: Vec<(String, Option<u64>)> = Vec::new();
    if let Some(s) = output(Command::new("nvidia-smi").args(["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"])) {
        for line in s.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let (name, mem) = line.rsplit_once(',').unwrap_or((line, ""));
            nvidia.push((name.trim().to_string(), mem.trim().parse().ok()));
        }
        names.extend(nvidia.iter().map(|(name, _)| name.clone()));
    }
    if let Some(s) = output(&mut Command::new("lspci")) {
        for line in s.lines() {
            if (line.contains("VGA compatible controller")
                || line.contains("3D controller")
                || line.contains("Display controller"))
                && let Some((_, name)) = line.split_once(": ")
            {
                names.push(name.trim().to_string());
            }
        }
    }
    // Without nvidia-smi and lspci: the kernel's vendor numbers of the cards.
    if names.is_empty()
        && let Ok(dir) = std::fs::read_dir("/sys/class/drm")
    {
        for entry in dir.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with("card") || name.contains('-') {
                continue;
            }
            match std::fs::read_to_string(entry.path().join("device/vendor")).unwrap_or_default().trim() {
                "0x10de" => names.push("NVIDIA card".into()),
                "0x1002" => names.push("AMD card".into()),
                _ => {}
            }
        }
    }
    let mut gpu = classify(&names);
    gpu.mem_mib = match gpu.vendor {
        Vendor::Nvidia => nvidia.iter().find(|(name, _)| *name == gpu.name).and_then(|(_, mem)| *mem),
        Vendor::Amd => amd_mem_mib(),
        Vendor::Other => None,
    };
    gpu
}

/// The memory of the AMD card (Linux: the kernel's driver says it in bytes); of several, the one with the most.
fn amd_mem_mib() -> Option<u64> {
    let read = |p: PathBuf| std::fs::read_to_string(p).ok().map(|s| s.trim().to_string());
    std::fs::read_dir("/sys/class/drm")
        .ok()?
        .flatten()
        .map(|e| e.path().join("device"))
        .filter(|d| read(d.join("vendor")).as_deref() == Some("0x1002"))
        .filter_map(|d| read(d.join("mem_info_vram_total"))?.parse::<u64>().ok())
        .max()
        .map(|bytes| bytes / (1024 * 1024))
}

#[cfg(windows)]
fn card_mem_windows(name: &str) -> Option<u64> {
    win::card_mem_mib(name)
}
#[cfg(not(windows))]
fn card_mem_windows(_name: &str) -> Option<u64> {
    None
}

/// The processor: its name and its cores, the fastest first, each with the numbers the system gives its threads.
#[derive(Clone, Debug, Default)]
pub struct Cpu {
    pub name: String,
    pub cores: Vec<Vec<usize>>,
}

impl Cpu {
    pub fn threads(&self) -> usize {
        self.cores.iter().map(Vec::len).sum()
    }
    /// A core with more than one thread (Hyper-Threading, SMT).
    pub fn paired(&self) -> bool {
        self.cores.iter().any(|c| c.len() > 1)
    }
    /// The processors of the first `cores` cores (the fastest): every thread of each, or one of each.
    pub fn pick(&self, cores: usize, every_thread: bool) -> Vec<usize> {
        let mut v: Vec<usize> = self
            .cores
            .iter()
            .take(cores.max(1))
            .flat_map(|c| c.iter().take(if every_thread { c.len() } else { 1 }))
            .copied()
            .collect();
        v.sort_unstable();
        v
    }
}

/// Cores from what is known of each processor: its number, a name for its core (the same for the threads of one
/// core) and how fast the core is. The fastest cores first (on a processor with two kinds of cores, the big ones),
/// then by number.
fn cores_of(mut seen: Vec<(usize, String, u64)>) -> Vec<Vec<usize>> {
    seen.sort_by_key(|s| s.0);
    let mut cores: Vec<(String, u64, Vec<usize>)> = Vec::new();
    for (n, key, speed) in seen {
        match cores.iter_mut().find(|c| c.0 == key) {
            Some(c) => {
                c.2.push(n);
                c.1 = c.1.max(speed);
            }
            None => cores.push((key, speed, vec![n])),
        }
    }
    cores.sort_by(|a, b| b.1.cmp(&a.1).then(a.2[0].cmp(&b.2[0])));
    cores.into_iter().map(|c| c.2).collect()
}

/// "0-3,8,10-11", the kernel's way of writing a list of processors, as numbers.
#[cfg_attr(windows, allow(dead_code))]
fn cpu_list(text: &str) -> Vec<usize> {
    let mut v = Vec::new();
    for part in text.trim().split(',') {
        match part.split_once('-') {
            Some((a, b)) => {
                if let (Ok(a), Ok(b)) = (a.trim().parse::<usize>(), b.trim().parse::<usize>()) {
                    v.extend(a..=b);
                }
            }
            None => v.extend(part.trim().parse::<usize>().ok()),
        }
    }
    v
}

/// Windows' list of cores (GetLogicalProcessorInformationEx, RelationProcessorCore): one record a core, with the
/// core's class (a higher one is a faster kind of core) and a bit for each of its threads. Processors past the
/// first 64 (a second group) are left out.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn windows_cores(buf: &[u8]) -> Vec<Vec<usize>> {
    let u32_at = |o: usize| buf.get(o..o + 4).map(|b| u32::from_ne_bytes([b[0], b[1], b[2], b[3]]));
    let (mut seen, mut at, mut core) = (Vec::new(), 0usize, 0usize);
    while let (Some(kind), Some(size)) = (u32_at(at), u32_at(at + 4)) {
        let size = size as usize;
        if size < 8 || at + size > buf.len() {
            break;
        }
        if kind == 0 && size >= 48 {
            let class = buf[at + 9] as u64;
            let mut mask = [0u8; 8];
            mask.copy_from_slice(&buf[at + 32..at + 40]);
            let (mask, group) = (u64::from_ne_bytes(mask), u16::from_ne_bytes([buf[at + 40], buf[at + 41]]));
            if group == 0 {
                seen.extend((0..64usize).filter(|bit| mask >> bit & 1 == 1).map(|bit| (bit, core.to_string(), class)));
                core += 1;
            }
        }
        at += size;
    }
    cores_of(seen)
}

/// The processor of this PC. Linux: from the kernel's files; Windows: from the system's own list.
pub fn cpu() -> Cpu {
    let (name, mut cores) = cpu_found();
    if cores.is_empty() {
        // not readable: as many cores of one thread as the system says it has processors
        cores = (0..std::thread::available_parallelism().map_or(1, |n| n.get())).map(|n| vec![n]).collect();
    }
    let name = name.replace("(R)", "").replace("(TM)", "").replace(" CPU", "");
    Cpu { name: name.split_whitespace().collect::<Vec<_>>().join(" "), cores }
}

#[cfg(not(windows))]
fn cpu_found() -> (String, Vec<Vec<usize>>) {
    let read = |p: PathBuf| std::fs::read_to_string(p).ok().map(|s| s.trim().to_string());
    let base = Path::new("/sys/devices/system/cpu");
    let seen = read(base.join("online"))
        .map(|t| cpu_list(&t))
        .unwrap_or_default()
        .into_iter()
        .map(|n| {
            let dir = base.join(format!("cpu{n}"));
            let core = read(dir.join("topology/thread_siblings_list")).unwrap_or_else(|| n.to_string());
            let speed = read(dir.join("cpufreq/cpuinfo_max_freq")).and_then(|s| s.parse().ok()).unwrap_or(0);
            (n, core, speed)
        })
        .collect();
    let info = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let name =
        info.lines().find(|l| l.starts_with("model name")).and_then(|l| l.split_once(':')).map(|(_, v)| v.trim().to_string());
    (name.unwrap_or_default(), cores_of(seen))
}

#[cfg(windows)]
fn cpu_found() -> (String, Vec<Vec<usize>>) {
    (win::cpu_name().unwrap_or_default(), win::cores())
}

/// What Windows itself is asked: the processor's cores and name, the memory, the card's memory, and holding a
/// started program to some of the processors.
#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    #[repr(C)]
    struct MemoryStatus {
        length: u32,
        load: u32,
        total_phys: u64,
        rest: [u64; 6],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLogicalProcessorInformationEx(relation: u32, buffer: *mut u8, length: *mut u32) -> i32;
        fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
        fn SetProcessAffinityMask(process: *mut c_void, mask: usize) -> i32;
        fn GetDiskFreeSpaceExW(dir: *const u16, free_to_caller: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    }
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(
            key: *mut c_void,
            subkey: *const u16,
            value: *const u16,
            flags: u32,
            kind: *mut u32,
            data: *mut c_void,
            size: *mut u32,
        ) -> i32;
    }

    /// HKEY_LOCAL_MACHINE
    fn machine() -> *mut c_void {
        0x8000_0002u32 as i32 as isize as *mut c_void
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// A text of the registry (under HKEY_LOCAL_MACHINE).
    fn reg_text(key: &str, value: &str) -> Option<String> {
        let (key, value) = (wide(key), wide(value));
        let mut buf = [0u16; 512];
        let mut size = (buf.len() * 2) as u32;
        // 0x2: a text (RRF_RT_REG_SZ)
        let rc =
            unsafe { RegGetValueW(machine(), key.as_ptr(), value.as_ptr(), 0x2, null_mut(), buf.as_mut_ptr().cast(), &mut size) };
        (rc == 0).then(|| {
            String::from_utf16_lossy(&buf[..(size as usize / 2).min(buf.len())]).trim_end_matches('\0').trim().to_string()
        })
    }

    /// A 64-bit number of the registry (under HKEY_LOCAL_MACHINE).
    fn reg_number(key: &str, value: &str) -> Option<u64> {
        let (key, value) = (wide(key), wide(value));
        let mut n = 0u64;
        let mut size = 8u32;
        // 0x48: a 64-bit number, or eight bytes (RRF_RT_QWORD)
        let rc = unsafe {
            RegGetValueW(machine(), key.as_ptr(), value.as_ptr(), 0x48, null_mut(), (&mut n as *mut u64).cast(), &mut size)
        };
        (rc == 0 && size == 8).then_some(n)
    }

    pub fn cpu_name() -> Option<String> {
        reg_text(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")
    }

    /// The memory of the card with this name: what its driver wrote down for it (the display adapters' own place
    /// in the registry).
    pub fn card_mem_mib(name: &str) -> Option<u64> {
        let class = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
        (0..16)
            .filter_map(|i| {
                let key = format!(r"{class}\{i:04}");
                let same = reg_text(&key, "DriverDesc")?.eq_ignore_ascii_case(name.trim());
                same.then(|| reg_number(&key, "HardwareInformation.qwMemorySize")).flatten()
            })
            .max()
            .map(|bytes| bytes / (1024 * 1024))
    }

    pub fn cores() -> Vec<Vec<usize>> {
        let mut len = 0u32;
        // the first call says how much room the list needs
        unsafe { GetLogicalProcessorInformationEx(0, null_mut(), &mut len) };
        if len == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u8; len as usize];
        if unsafe { GetLogicalProcessorInformationEx(0, buf.as_mut_ptr(), &mut len) } == 0 {
            return Vec::new();
        }
        super::windows_cores(&buf[..(len as usize).min(buf.len())])
    }

    pub fn mem_total_kib() -> Option<u64> {
        let mut st = MemoryStatus { length: std::mem::size_of::<MemoryStatus>() as u32, load: 0, total_phys: 0, rest: [0; 6] };
        (unsafe { GlobalMemoryStatusEx(&mut st) } != 0).then(|| st.total_phys / 1024)
    }

    /// The free space, in bytes, of the drive a folder is on.
    pub fn free_bytes(dir: &std::path::Path) -> Option<u64> {
        let dir = wide(&dir.to_string_lossy());
        let mut free = 0u64;
        (unsafe { GetDiskFreeSpaceExW(dir.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) } != 0).then_some(free)
    }

    /// Holds a started program, and what it starts, to these processors. False when Windows refused.
    pub fn hold_to(child: &std::process::Child, cpus: &[usize]) -> bool {
        use std::os::windows::io::AsRawHandle;
        let mask = cpus.iter().filter(|c| **c < usize::BITS as usize).fold(0usize, |m, c| m | 1 << c);
        mask != 0 && unsafe { SetProcessAffinityMask(child.as_raw_handle().cast(), mask) } != 0
    }
}

#[cfg(windows)]
pub use win::hold_to;

pub fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default()
}

/// A path without the `\\?\` Windows puts in front of a full path it has worked out (`\\?\C:\Games` is
/// `C:\Games`, `\\?\UNC\pc\share` is `\\pc\share`): scripts, compilers and some games do not take that form.
pub fn plain(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    match s.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => p.to_path_buf(),
    }
}

/// Windows PowerShell, which every Windows has: from Windows' own folder, not from PATH.
pub fn powershell() -> Option<PathBuf> {
    let own = std::env::var_os("SystemRoot")
        .map(|r| PathBuf::from(r).join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe"));
    own.filter(|p| p.is_file()).or_else(|| which("powershell.exe"))
}

/// Whether what a build needs is on this PC: on Windows Git, Rust and Visual Studio's C++ Build Tools (what the
/// scripts' Need-Tools looks for). Elsewhere yes: the scripts there check it themselves and ask nothing.
pub fn build_tools() -> bool {
    has_git() && has_rust() && has_cpp()
}

pub fn has_git() -> bool {
    !cfg!(windows) || which("git.exe").is_some()
}

pub fn has_rust() -> bool {
    let cargo = std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".cargo").join("bin"));
    let have = |name: &str| which(name).is_some() || cargo.as_ref().is_some_and(|d| d.join(name).is_file());
    !cfg!(windows) || (have("rustup.exe") && have("cargo.exe"))
}

/// A Visual Studio, or its Build Tools, with the C++ compiler.
pub fn has_cpp() -> bool {
    if !cfg!(windows) {
        return true;
    }
    let vswhere = std::env::var_os("ProgramFiles(x86)")
        .map(|p| PathBuf::from(p).join("Microsoft Visual Studio").join("Installer").join("vswhere.exe"));
    let found = vswhere.filter(|v| v.is_file()).and_then(|v| {
        output(Command::new(v).args([
            "-products",
            "*",
            "-requires",
            "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
            "-property",
            "installationPath",
        ]))
    });
    found.is_some_and(|o| !o.trim().is_empty())
}

/// Whether Python 3 is on this PC under the name Leila's own build script calls it by (`python`). Windows has a
/// stand-in of that name which only points at the Store: it prints no version. Elsewhere yes: the script there
/// checks it itself.
pub fn python() -> bool {
    if !cfg!(windows) {
        return true;
    }
    let is_3 = |exe: PathBuf| {
        output(Command::new(exe).arg("--version").stdin(std::process::Stdio::null()))
            .is_some_and(|v| v.trim_start().starts_with("Python 3"))
    };
    is_3(PathBuf::from("python.exe")) || which("python.exe").is_some_and(is_3)
}

/// What installers added to PATH since this program started (Windows): `which` looks there too.
static ADDED_PATH: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// Reads PATH again as Windows has it now, for programs that were installed while this one runs.
pub fn refresh_path() {
    if !cfg!(windows) {
        return;
    }
    let Some(shell) = powershell() else { return };
    let line =
        "[Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [Environment]::GetEnvironmentVariable('Path','User')";
    if let Some(text) =
        output(Command::new(shell).args(["-NoProfile", "-NonInteractive", "-Command", line]).stdin(std::process::Stdio::null()))
    {
        *ADDED_PATH.lock().unwrap() = std::env::split_paths(text.trim()).filter(|d| d.is_absolute()).collect();
    }
}

/// A program on the PATH.
pub fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
    dirs.extend(ADDED_PATH.lock().unwrap().iter().cloned());
    dirs.into_iter().map(|d| d.join(name)).find(|p| p.is_file())
}

#[derive(Clone, Debug)]
pub struct Proton {
    /// The folder with Proton's `proton` script.
    pub dir: PathBuf,
    /// Steam's own folder (STEAM_COMPAT_CLIENT_INSTALL_PATH).
    pub steam_root: PathBuf,
    pub name: String,
}

impl Proton {
    /// Its name for the window. Valve names its current build "Proton - Experimental", which reads as a word about
    /// the game on Linux: the window says what it is instead.
    pub fn shown(&self) -> String {
        if self.name.to_lowercase().contains("experimental") { "Proton, Steam's newest".to_string() } else { self.name.clone() }
    }
}

/// Steam's folders, in the usual places of a native, a Flatpak and a Snap install.
fn steam_roots() -> Vec<PathBuf> {
    let home = home();
    let mut roots: Vec<PathBuf> = Vec::new();
    for rel in [
        ".steam/steam",
        ".steam/root",
        ".local/share/Steam",
        "snap/steam/common/.local/share/Steam",
        ".var/app/com.valvesoftware.Steam/data/Steam",
        ".var/app/com.valvesoftware.Steam/.local/share/Steam",
    ] {
        let p = home.join(rel);
        if p.join("steamapps").is_dir() {
            let real = p.canonicalize().unwrap_or(p);
            if !roots.contains(&real) {
                roots.push(real);
            }
        }
    }
    roots
}

/// The library folders a Steam folder lists in steamapps/libraryfolders.vdf, itself first.
fn libraries(root: &Path) -> Vec<PathBuf> {
    let mut libs = vec![root.to_path_buf()];
    if let Ok(text) = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
        for line in text.lines() {
            let parts: Vec<&str> = line.split('"').collect();
            // 	"path"		"/mnt/games/SteamLibrary"
            if parts.len() >= 4 && parts[1] == "path" {
                let p = PathBuf::from(parts[3].replace("\\\\", "\\"));
                if p.is_dir() && !libs.contains(&p) {
                    libs.push(p);
                }
            }
        }
    }
    libs
}

/// Proton Experimental if Steam has it, else the newest other Proton (Steam's or one in compatibilitytools.d).
/// `chosen`: a Proton folder named in the settings, used when it has a `proton` script.
pub fn find_proton(chosen: Option<&Path>) -> Option<Proton> {
    let roots = steam_roots();
    let steam_root = roots.first().cloned().unwrap_or_else(|| home().join(".steam/steam"));
    if let Some(dir) = chosen.filter(|d| d.join("proton").is_file()) {
        let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        return Some(Proton { dir: dir.to_path_buf(), steam_root, name });
    }
    let mut found: Vec<(PathBuf, PathBuf)> = Vec::new();
    for root in &roots {
        for lib in libraries(root) {
            if let Ok(dir) = std::fs::read_dir(lib.join("steamapps/common")) {
                for e in dir.flatten() {
                    let n = e.file_name().to_string_lossy().into_owned();
                    if n.starts_with("Proton") && e.path().join("proton").is_file() {
                        found.push((e.path(), root.clone()));
                    }
                }
            }
        }
        if let Ok(dir) = std::fs::read_dir(root.join("compatibilitytools.d")) {
            for e in dir.flatten() {
                if e.path().join("proton").is_file() {
                    found.push((e.path(), root.clone()));
                }
            }
        }
    }
    let name_of = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if let Some((dir, root)) = found.iter().find(|(d, _)| name_of(d) == "Proton - Experimental") {
        return Some(Proton { name: name_of(dir), dir: dir.clone(), steam_root: root.clone() });
    }
    found.sort_by_key(|(d, _)| version_key(&name_of(d)));
    found.pop().map(|(dir, root)| Proton { name: name_of(&dir), dir, steam_root: root })
}

/// "Proton 10.0" before "Proton 9.0", "GE-Proton10-25" before "GE-Proton10-3".
fn version_key(name: &str) -> Vec<u64> {
    name.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect()
}

/// The free space, in bytes, of the drive a folder is on.
#[cfg(not(windows))]
fn free_bytes(dir: &Path) -> Option<u64> {
    // the last line of `df -Pk <dir>`: device, size, used, free (all in KiB), ...
    let text = output(Command::new("df").arg("-Pk").arg(dir))?;
    text.lines().last()?.split_whitespace().nth(3)?.parse::<u64>().ok().map(|kib| kib * 1024)
}
#[cfg(windows)]
use win::free_bytes;

/// Whether two folders are on the same drive. A folder that is not there yet counts as where it would be made.
#[cfg(windows)]
pub fn same_drive(a: &Path, b: &Path) -> bool {
    use std::path::{Component, Prefix};
    let drive = |p: &Path| match p.components().next() {
        Some(Component::Prefix(pre)) => match pre.kind() {
            Prefix::Disk(d) | Prefix::VerbatimDisk(d) => Some(format!("{}:", (d as char).to_ascii_uppercase())),
            _ => Some(pre.as_os_str().to_string_lossy().to_ascii_uppercase()),
        },
        _ => None,
    };
    drive(a) == drive(b)
}
#[cfg(not(windows))]
pub fn same_drive(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let drive = |p: &Path| p.ancestors().find_map(|d| std::fs::metadata(d).ok()).map(|m| m.dev());
    drive(a) == drive(b)
}

/// The free space, in whole GiB, of the drive a folder is on.
pub fn free_gib(dir: &Path) -> Option<u64> {
    free_bytes(dir).map(|b| b >> 30)
}

/// The PC's memory in KiB.
#[cfg(not(windows))]
pub fn mem_total_kib() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = text.lines().find(|l| l.starts_with("MemTotal:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

/// glibc 2.43 brought a new atan2f, and a program linked there asks for that one, so it would not start on an older
/// Linux. Ours (through atan2, which every glibc has) keeps Play starting on glibc 2.35 and later.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[unsafe(no_mangle)]
pub extern "C" fn atan2f(y: f32, x: f32) -> f32 {
    (y as f64).atan2(x as f64) as f32
}

/// Windows: whether Microsoft's Visual C++ runtime is installed (every layer's program needs it; Play itself has it
/// built in).
pub fn vc_runtime_present() -> bool {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let dir = std::path::Path::new(&root).join("System32");
    ["vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll"].iter().all(|f| dir.join(f).is_file())
}
#[cfg(windows)]
pub use win::mem_total_kib;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nvidia_wins_over_amd_and_corporation_is_not_ati() {
        let g = classify(&["Advanced Micro Devices, Inc. [AMD/ATI] Raphael".into(), "NVIDIA Corporation GA104".into()]);
        assert_eq!(g.vendor, Vendor::Nvidia);
        let g = classify(&["Intel UHD 770".into(), "AMD Radeon RX 9070 XT".into()]);
        assert_eq!(g.vendor, Vendor::Amd);
    }

    #[test]
    fn cores_are_grouped_and_the_fast_ones_come_first() {
        // two small cores (4, 5) and two big ones with two threads each (0+1, 2+3), as the kernel lists them
        let seen = vec![
            (4, "4".to_string(), 3_300_000),
            (5, "5".to_string(), 3_300_000),
            (0, "0-1".to_string(), 4_400_000),
            (1, "0-1".to_string(), 4_400_000),
            (2, "2-3".to_string(), 4_400_000),
            (3, "2-3".to_string(), 4_400_000),
        ];
        let cpu = Cpu { name: String::new(), cores: cores_of(seen) };
        assert_eq!(cpu.cores, [vec![0, 1], vec![2, 3], vec![4], vec![5]]);
        assert_eq!(cpu.threads(), 6);
        assert!(cpu.paired());
        assert_eq!(cpu.pick(2, true), [0, 1, 2, 3]);
        assert_eq!(cpu.pick(2, false), [0, 2]);
        assert_eq!(cpu.pick(3, false), [0, 2, 4]);
        assert_eq!(cpu.pick(99, true), [0, 1, 2, 3, 4, 5]);
        assert_eq!(cpu_list("0-3,8,10-11\n"), [0, 1, 2, 3, 8, 10, 11]);
    }

    #[test]
    fn windows_list_of_cores_is_read() {
        // one record a core: kind 0, 48 bytes, the class at 9, the threads' bits at 32, the group at 40
        let record = |class: u8, mask: u64| {
            let mut r = vec![0u8; 48];
            r[4..8].copy_from_slice(&48u32.to_ne_bytes());
            r[9] = class;
            r[30..32].copy_from_slice(&1u16.to_ne_bytes());
            r[32..40].copy_from_slice(&mask.to_ne_bytes());
            r
        };
        // a small core on processor 0, a big one on 1 and 2; then a record of another kind, which is passed over
        let mut buf = [record(0, 0b001), record(1, 0b110)].concat();
        let mut other = vec![0u8; 24];
        other[0..4].copy_from_slice(&3u32.to_ne_bytes());
        other[4..8].copy_from_slice(&24u32.to_ne_bytes());
        buf.extend(other);
        assert_eq!(windows_cores(&buf), [vec![1, 2], vec![0]]);
        assert!(windows_cores(&buf[..20]).is_empty());
    }

    #[test]
    fn a_full_windows_path_loses_its_mark() {
        assert_eq!(plain(Path::new(r"\\?\C:\Games\PlayVice")), PathBuf::from(r"C:\Games\PlayVice"));
        assert_eq!(plain(Path::new(r"\\?\UNC\pc\share\x")), PathBuf::from(r"\\pc\share\x"));
        assert_eq!(plain(Path::new(r"C:\Games")), PathBuf::from(r"C:\Games"));
        assert_eq!(plain(Path::new("/home/x/Games")), PathBuf::from("/home/x/Games"));
    }

    #[test]
    fn newer_proton_sorts_last() {
        let mut v = ["Proton 9.0", "Proton 10.0", "GE-Proton10-3", "GE-Proton10-25"];
        v.sort_by_key(|n| version_key(n));
        assert_eq!(v.last(), Some(&"GE-Proton10-25"));
    }
}
