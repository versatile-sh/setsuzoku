//! Builds the screen only when its feature is on and its folder is there.

fn main() {
    println!("cargo::rustc-check-cfg=cfg(screen)");
    println!("cargo::rerun-if-changed=src/screen");
    if std::env::var_os("CARGO_FEATURE_SCREEN").is_some() && std::path::Path::new("src/screen/mod.rs").exists() {
        println!("cargo::rustc-cfg=screen");
    }
}
