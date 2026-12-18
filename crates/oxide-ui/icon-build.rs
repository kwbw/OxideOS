#[path = "src/crystal.rs"]
mod crystal;
use crystal::Glyph;
use std::{env, fs, path::PathBuf, process::Command};

fn ico(g: Glyph) -> Vec<u8> {
    let sizes = [16usize, 24, 32, 48, 64, 128, 256];
    let mut head = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut body = Vec::new();
    for n in sizes {
        let stride = n.div_ceil(32) * 4;
        let len = 40 + n * n * 4 + stride * n;
        head.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        head.extend((len as u32).to_le_bytes());
        head.extend(((6 + 16 * sizes.len() + body.len()) as u32).to_le_bytes());
        for v in [
            40,
            n as u32,
            2 * n as u32,
            0x00200001,
            0,
            (4 * n * n) as u32,
            0,
            0,
            0,
            0,
        ] {
            body.extend(v.to_le_bytes());
        }
        let pixels = g.rgba(n);
        let mut mask = vec![0u8; stride * n];
        for (y, row) in pixels.chunks_exact(n * 4).rev().enumerate() {
            for (x, p) in row.chunks_exact(4).enumerate() {
                body.extend([p[2], p[1], p[0], p[3]]);
                if p[3] == 0 {
                    mask[y * stride + x / 8] |= 128 >> (x % 8);
                }
            }
        }
        body.extend(mask);
    }
    head.extend(body);
    head
}
fn main() {
    println!("cargo:rerun-if-changed=../../crates/oxide-ui/src/crystal.rs");
    println!("cargo:rerun-if-changed=../../crates/oxide-ui/icon-build.rs");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let g = match env!("CARGO_PKG_NAME") {
        "oxide-start" => Glyph::Start,
        "oxide-files" => Glyph::Files,
        "oxide-photos" => Glyph::Photos,
        "oxide-browser" => Glyph::Browser,
        "oxide-writer" => Glyph::Writer,
        "oxide-monitor" => Glyph::Monitor,
        _ => panic!("Unknown application"),
    };
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("crystal.ico"), ico(g)).unwrap();
    fs::write(out.join("icon.rc"), "1 ICON \"crystal.ico\"\r\n").unwrap();
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join(r"Windows Kits\10\bin");
    let rc = fs::read_dir(sdk)
        .into_iter()
        .flatten()
        .flatten()
        .map(|p| p.path().join(r"x64\rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .unwrap_or_else(|| "rc.exe".into());
    let status = Command::new(rc)
        .current_dir(&out)
        .args(["/nologo", "/fo", "icon.res", "icon.rc"])
        .status()
        .expect("Windows SDK rc.exe");
    assert!(status.success());
    println!(
        "cargo:rustc-link-arg-bins={}",
        out.join("icon.res").display()
    );
}
