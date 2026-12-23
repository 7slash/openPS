//! cargo build --release && cargo run --release --example bundle
//! Produce a local .app using only the macOS system packaging tools.
#![forbid(unsafe_code)]
use std::fs;
use std::io::{Error, Result};
use std::path::Path;
use std::process::Command;

fn run(cmd: &mut Command) -> Result<()> {
    if !cmd.status()?.success() {
        return Err(Error::other(format!("Command failed: {cmd:?}")));
    }
    Ok(())
}

// Original mark in a 1024 px true-color TGA, BGRA pixels, origin at top left.
// The six brass bars echo the keyboard and the logo on the instrument.
fn icon() -> Vec<u8> {
    let mut out = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 4, 32, 40];
    for row in 0..1024 {
        let y = row as f64 + 0.5;
        for col in 0..1024 {
            let x = col as f64 + 0.5;
            let bound = ((x - 512.).abs() - 236.)
                .max(0.)
                .hypot(((y - 512.).abs() - 236.).max(0.));
            let mut lum = 14. + 25. * (1. - y / 1024.) + 7. * (1. - x / 1024.);
            if bound > 171. {
                lum += 18.;
            }
            let mut pixel = [
                lum as u8 + 3,
                lum as u8 + 2,
                lum as u8,
                if bound <= 176. { 255 } else { 0 },
            ];
            for (i, top) in [376., 240., 300., 387., 480., 550.].into_iter().enumerate() {
                let dx = x - (262. + 100. * i as f64);
                let dy = y - y.clamp(top + 32., 733.);
                if dx * dx + dy * dy <= 32. * 32. {
                    let bright = 32. * (1. - y / 1024.) - 0.25 * dx;
                    pixel = [
                        (107. + bright) as u8,
                        (176. + bright) as u8,
                        (219. + bright) as u8,
                        255,
                    ];
                }
            }
            out.extend_from_slice(&pixel);
        }
    }
    out
}

fn main() -> Result<()> {
    if !cfg!(target_os = "macos") {
        return Err(Error::other("App packaging requires macOS"));
    }
    let app = Path::new("dist/openPS.app");
    let contents = app.join("Contents");
    let binary = contents.join("MacOS/openPS");
    let dir = contents.join("Resources");
    fs::create_dir_all(&dir)?;
    fs::create_dir_all(contents.join("MacOS"))?;
    fs::copy("macos/Info.plist", contents.join("Info.plist"))?;
    fs::copy("LICENSE", dir.join("LICENSE.txt"))?;
    // A previous build may still be running. Replace its directory entry
    // without truncating executable pages mapped by the existing process.
    let staged = Path::new("target/openPS.new");
    fs::copy("target/release/openps", staged)?;
    fs::rename(staged, binary)?;
    let source = Path::new("target/openPS.tga");
    let set = Path::new("target/openPS.iconset");
    fs::create_dir_all(set)?;
    fs::write(source, icon())?;
    for n in [16, 32, 128, 256, 512] {
        for factor in [1, 2] {
            let suffix = if factor == 1 { "" } else { "@2x" };
            let file = set.join(format!("icon_{n}x{n}{suffix}.png"));
            run(Command::new("/usr/bin/sips")
                .args(["-s", "format", "png", "-Z"])
                .arg((n * factor).to_string())
                .arg(source)
                .arg("--out")
                .arg(file))?;
        }
    }
    run(Command::new("/usr/bin/iconutil")
        .args(["--convert", "icns", "--output"])
        .arg(dir.join("openPS.icns"))
        .arg(set))?;
    run(Command::new("/usr/bin/codesign")
        .args(["--force", "--sign", "-"])
        .arg(app))?;
    run(Command::new("/usr/bin/codesign")
        .args(["--verify", "--strict"])
        .arg(app))?;
    println!("Built {}", app.display());
    Ok(())
}
