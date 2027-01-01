use std::path::Path;
use std::process::Command;

fn main() {
    // On Windows builds, embed assets/astro-explorer.ico as the .exe icon when windres is available.
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }
    let ico = Path::new("assets/astro-explorer.ico");
    if !ico.exists() {
        return;
    }
    let out_dir = std::env::var("OUT_DIR").unwrap_or_default();
    let rc_path = Path::new(&out_dir).join("astro_explorer.rc");
    let obj_path = Path::new(&out_dir).join("astro_explorer_res.o");
    let abs_ico = std::fs::canonicalize(ico)
        .unwrap_or_else(|_| ico.to_path_buf())
        .display()
        .to_string()
        .replace('\\', "/");
    let rc_body = format!("1 ICON \"{abs_ico}\"\n");
    if std::fs::write(&rc_path, rc_body).is_err() {
        return;
    }
    for windres in ["x86_64-w64-mingw32-windres", "windres"] {
        if let Ok(status) = Command::new(windres)
            .args([rc_path.to_str().unwrap_or(""), "-O", "coff", "-o", obj_path.to_str().unwrap_or("")])
            .status()
        {
            if status.success() {
                println!("cargo:rustc-link-arg={}", obj_path.display());
                return;
            }
        }
    }
}
