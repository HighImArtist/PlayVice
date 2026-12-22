//! A PlayStation controller's touchpad click as a key press, for the LarpCity cards on Linux: larp switches the
//! title's first-person view on F7, and through Proton's controller layer the touchpad click reaches the game as
//! nothing at all. So while such a game runs, the click is read here from the controller's own reports
//! (/dev/hidraw*, which the logged-in user may read) and F7 is pressed on a keyboard made for it (/dev/uinput).
//!
//! Linux also lists the touchpad as a pointing device, so a thumb on it moves the mouse in the game and a click is
//! a left mouse click. For as long as the game runs that device is switched off in KWin, and switched back on after
//! (only when it was on before). A note in the user's state folder says that it was this that switched it off, so
//! a run that was killed before it could switch it back on is made good by the next one. Without KWin nothing is
//! switched; the click still presses the key.

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const KEY_F7: u16 = 65;
const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const UI_SET_EVBIT: std::ffi::c_ulong = 0x4004_5564;
const UI_SET_KEYBIT: std::ffi::c_ulong = 0x4004_5565;
const UI_DEV_CREATE: std::ffi::c_ulong = 0x5501;

unsafe extern "C" {
    fn ioctl(fd: std::ffi::c_int, request: std::ffi::c_ulong, ...) -> std::ffi::c_int;
}

/// Whether the touchpad is held down in one input report of a DualSense or DualSense Edge; None for a report of
/// another kind. USB sends report 0x01 with the buttons from byte 8; Bluetooth sends 0x31 (one byte further in),
/// or the short 0x01 with the buttons from byte 5 until the full one was asked for.
pub fn click(bluetooth: bool, report: &[u8]) -> Option<bool> {
    let at = match (bluetooth, *report.first()?) {
        (false, 0x01) => 10,
        (true, 0x31) => 11,
        (true, 0x01) => 7,
        _ => return None,
    };
    report.get(at).map(|b| b & 0x02 != 0)
}

/// `(vendor is Sony and the product a DualSense or DualSense Edge, over Bluetooth)` from a HID device's uevent.
pub fn dualsense(uevent: &str) -> Option<bool> {
    let id = uevent.lines().find_map(|l| l.strip_prefix("HID_ID="))?;
    let mut parts = id.split(':').map(|p| u32::from_str_radix(p, 16).ok());
    let (bus, vendor, product) = (parts.next()??, parts.next()??, parts.next()??);
    (vendor == 0x054C && matches!(product, 0x0CE6 | 0x0DF2)).then_some(bus == 0x0005)
}

/// The product number of a PlayStation controller the layers read by themselves (DualShock 4, its wireless adapter,
/// DualSense, DualSense Edge), from a HID device's uevent.
pub fn playstation(uevent: &str) -> Option<u32> {
    let id = uevent.lines().find_map(|l| l.strip_prefix("HID_ID="))?;
    let mut parts = id.split(':').map(|p| u32::from_str_radix(p, 16).ok());
    let (_bus, vendor, product) = (parts.next()??, parts.next()??, parts.next()??);
    (vendor == 0x054C && matches!(product, 0x05C4 | 0x09CC | 0x0BA0 | 0x0CE6 | 0x0DF2))
        .then_some(product)
}

/// The PlayStation controllers connected now: each one's report device and product number.
pub fn pads() -> Vec<(PathBuf, u32)> {
    let Ok(dir) = std::fs::read_dir("/sys/class/hidraw") else {
        return vec![];
    };
    let mut all: Vec<_> = dir.flatten().collect();
    all.sort_by_key(|e| e.file_name());
    all.into_iter()
        .filter_map(|e| {
            Some((
                Path::new("/dev").join(e.file_name()),
                playstation(&std::fs::read_to_string(e.path().join("device/uevent")).ok()?)?,
            ))
        })
        .collect()
}

/// What Proton is told so that Wine shows those controllers to the game as they are (PROTON_ENABLE_HIDRAW), instead
/// of as an Xbox controller: `0x054C/0x0DF2`, one a product, in order.
pub fn hidraw_list(products: &[u32]) -> String {
    let mut seen: Vec<u32> = products.to_vec();
    seen.sort_unstable();
    seen.dedup();
    seen.iter()
        .map(|p| format!("0x054C/0x{p:04X}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// The first DualSense Linux lists: its report device, whether over Bluetooth, and its folder in /sys.
fn find() -> Option<(PathBuf, bool, PathBuf)> {
    let mut all: Vec<_> = std::fs::read_dir("/sys/class/hidraw").ok()?.flatten().collect();
    all.sort_by_key(|e| e.file_name());
    all.into_iter().find_map(|e| {
        let sys = e.path().join("device");
        let bluetooth = dualsense(&std::fs::read_to_string(sys.join("uevent")).ok()?)?;
        Some((Path::new("/dev").join(e.file_name()), bluetooth, sys))
    })
}

/// The touchpad's pointing device of the controller in `sys`, as KWin names it (`event11`).
fn pointer(sys: &Path) -> Option<String> {
    std::fs::read_dir(sys.join("input")).ok()?.flatten().find_map(|input| {
        let name = std::fs::read_to_string(input.path().join("name")).ok()?;
        if !name.trim().ends_with("Touchpad") {
            return None;
        }
        std::fs::read_dir(input.path()).ok()?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.starts_with("event"))
    })
}

fn kwin(event: &str, verb: &str, value: &[&str]) -> Option<String> {
    let path = format!("/org/kde/KWin/InputDevice/{event}");
    let out = std::process::Command::new("busctl")
        .args(["--user", verb, "org.kde.KWin", &path, "org.kde.KWin.InputDevice", "enabled"])
        .args(value)
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The note that the touchpad's pointing device is off because of a run of this: `playvice/touchpad-pointer-off`
/// in the user's state folder.
fn note() -> Option<PathBuf> {
    let state = std::env::var_os("XDG_STATE_HOME").filter(|v| !v.is_empty()).map(PathBuf::from);
    let state = state.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/state")))?;
    Some(state.join("playvice").join("touchpad-pointer-off"))
}

/// The touchpad's pointing device, switched off in KWin until this is dropped: when it was on, or was left off by
/// an earlier run of this ([`note`]). Off by the player's own choice, it is left alone.
struct PointerOff(Option<String>);

impl PointerOff {
    fn new(sys: &Path) -> Self {
        let Some(event) = pointer(sys) else { return PointerOff(None) };
        let note = note();
        match kwin(&event, "get-property", &[]).as_deref() {
            Some("b true") => {
                if let Some(n) = &note {
                    let _ = n.parent().map(std::fs::create_dir_all);
                    let _ = std::fs::write(n, &event);
                }
                PointerOff(kwin(&event, "set-property", &["b", "false"]).map(|_| event))
            }
            Some("b false") if note.is_some_and(|n| n.is_file()) => PointerOff(Some(event)),
            _ => PointerOff(None),
        }
    }
}

impl Drop for PointerOff {
    fn drop(&mut self) {
        if let Some(e) = &self.0
            && kwin(e, "set-property", &["b", "true"]).is_some()
            && let Some(n) = note()
        {
            let _ = std::fs::remove_file(n);
        }
    }
}

/// A keyboard with one key (F7), there until it is dropped.
struct Key(File);

impl Key {
    fn new() -> std::io::Result<Self> {
        let mut f = std::fs::OpenOptions::new().write(true).open("/dev/uinput")?;
        let fd = f.as_raw_fd();
        // SAFETY: the two requests take one integer each, the third none; `fd` is open for the whole call.
        let ok = unsafe { ioctl(fd, UI_SET_EVBIT, std::ffi::c_int::from(EV_KEY)) >= 0 && ioctl(fd, UI_SET_KEYBIT, std::ffi::c_int::from(KEY_F7)) >= 0 };
        if !ok {
            return Err(std::io::Error::last_os_error());
        }
        // struct uinput_user_dev: the name (80 bytes), bus, vendor, product, version (2 bytes each), then the force
        // feedback count and four tables of 64 axis values, all zero
        let mut dev = [0u8; 80 + 8 + 4 + 4 * 64 * 4];
        let name = b"PlayVice touchpad key";
        dev[..name.len()].copy_from_slice(name);
        dev[80..82].copy_from_slice(&0x06u16.to_ne_bytes());
        f.write_all(&dev)?;
        // SAFETY: as above.
        if unsafe { ioctl(fd, UI_DEV_CREATE) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Key(f))
    }

    fn send(&mut self, kind: u16, code: u16, value: i32) {
        // struct input_event on 64-bit Linux: a 16-byte time (the kernel fills it in), type, code, value
        let mut ev = [0u8; 24];
        ev[16..18].copy_from_slice(&kind.to_ne_bytes());
        ev[18..20].copy_from_slice(&code.to_ne_bytes());
        ev[20..24].copy_from_slice(&value.to_ne_bytes());
        let _ = self.0.write_all(&ev);
    }

    /// Down, long enough for a game that looks once a frame, and up.
    fn press(&mut self) {
        self.send(EV_KEY, KEY_F7, 1);
        self.send(EV_SYN, 0, 0);
        std::thread::sleep(Duration::from_millis(90));
        self.send(EV_KEY, KEY_F7, 0);
        self.send(EV_SYN, 0, 0);
    }
}

/// Presses F7 at every touchpad click until `done` says so (asked at every report of the controller, some 250 a
/// second, and once a second without one). A controller that is not there, or goes away, is looked for again.
pub fn run(done: impl Fn() -> bool) -> Result<(), String> {
    let mut key = Key::new().map_err(|e| format!("/dev/uinput: {e}"))?;
    while !done() {
        let pad = find().and_then(|(dev, bluetooth, sys)| Some((File::open(dev).ok()?, bluetooth, sys)));
        let Some((mut pad, bluetooth, sys)) = pad else {
            std::thread::sleep(Duration::from_secs(1));
            continue;
        };
        let _pointer = PointerOff::new(&sys);
        let (mut held, mut last, mut report) = (false, Instant::now() - Duration::from_secs(1), [0u8; 128]);
        while !done() {
            let Ok(n) = pad.read(&mut report) else { break };
            let Some(now) = click(bluetooth, &report[..n]) else { continue };
            if now && !held && last.elapsed() > Duration::from_millis(300) {
                key.press();
                last = Instant::now();
            }
            held = now;
        }
    }
    Ok(())
}

/// [`run`] on a thread of its own, until this is dropped.
pub struct Running(Arc<AtomicBool>, Option<std::thread::JoinHandle<()>>);

impl Running {
    pub fn start() -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            if let Err(e) = run(|| flag.load(Ordering::Acquire)) {
                eprintln!("touchpad key: {e}");
            }
        });
        Running(stop, Some(thread))
    }
}

impl Drop for Running {
    /// Waits a moment for the thread, so that the touchpad is a pointing device again before the program can end.
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
        let t0 = Instant::now();
        while self.1.as_ref().is_some_and(|t| !t.is_finished()) && t0.elapsed() < Duration::from_millis(1500) {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_click_is_read_from_the_report_the_connection_sends() {
        let mut usb = [0u8; 64];
        usb[0] = 0x01;
        assert_eq!(click(false, &usb), Some(false));
        usb[10] = 0x02;
        assert_eq!(click(false, &usb), Some(true));
        // the PS button and the Edge's back buttons share the byte
        usb[10] = 0xF1;
        assert_eq!(click(false, &usb), Some(false));
        let mut bt = [0u8; 78];
        bt[0] = 0x31;
        bt[11] = 0x02;
        assert_eq!(click(true, &bt), Some(true));
        assert_eq!(click(true, &[0x01, 0, 0, 0, 0, 0, 0, 0x02, 0, 0]), Some(true));
        assert_eq!(click(false, &[0x31; 64]), None);
        assert_eq!(click(false, &[]), None);
        assert_eq!(click(false, &[0x01, 0]), None);
    }

    #[test]
    fn only_a_dualsense_is_read() {
        assert_eq!(dualsense("DRIVER=playstation\nHID_ID=0003:0000054C:00000DF2\nHID_NAME=x\n"), Some(false));
        assert_eq!(dualsense("HID_ID=0005:0000054C:00000CE6\n"), Some(true));
        assert_eq!(dualsense("HID_ID=0003:0000054C:000009CC\n"), None);
        assert_eq!(dualsense("HID_ID=0003:0000045E:00000B13\n"), None);
        assert_eq!(dualsense("HID_NAME=x\n"), None);
        assert_eq!(
            playstation("DRIVER=playstation\nHID_ID=0003:0000054C:00000DF2\n"),
            Some(0x0DF2)
        );
        assert_eq!(playstation("HID_ID=0005:0000054C:000009CC\n"), Some(0x09CC));
        assert_eq!(playstation("HID_ID=0003:0000045E:00000B13\n"), None);
        assert_eq!(
            hidraw_list(&[0x0DF2, 0x0CE6, 0x0DF2]),
            "0x054C/0x0CE6,0x054C/0x0DF2"
        );
        assert_eq!(hidraw_list(&[]), "");
    }
}
