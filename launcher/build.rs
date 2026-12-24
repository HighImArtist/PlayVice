//! For the Windows program: PlayVice's picture as its icon (what Explorer and the taskbar show). The picture is
//! drawn by src/icon.rs and written here as a resource file, which the linker takes as it is: no resource compiler.

#[path = "src/icon.rs"]
mod icon;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-env-changed=PLAY_UPDATE_URL");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("playvice.res");
    std::fs::write(&out, icon::windows_res()).expect("the icon's resource file");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
