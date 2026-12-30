//! Link the precompiled Windows resources: icon, version and manifest.
fn main() {
    println!("cargo::rerun-if-changed=windows");
    let var = |name| std::env::var(name).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") == "windows" && var("CARGO_CFG_TARGET_ARCH") == "x86_64" {
        let file = match var("CARGO_CFG_TARGET_ENV").as_str() {
            "msvc" => "openps.res",
            _ => "openps.o",
        };
        println!(
            "cargo::rustc-link-arg-bins={}/windows/{file}",
            var("CARGO_MANIFEST_DIR")
        );
    }
}
