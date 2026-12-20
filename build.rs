//! Gives `snake.exe` its icon. Other targets, such as the web build, need nothing.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/ico.rs");
    println!("cargo:rerun-if-changed=src/icon_art.rs");
    #[cfg(windows)]
    windows::embed_icon();
}

/// `cfg(windows)` is the machine that compiles; `CARGO_CFG_TARGET_OS` is where the game will run.
#[cfg(windows)]
mod windows {
    use std::{env, fs, path::Path};

    #[path = "../build/ico.rs"]
    mod ico;
    #[path = "../src/icon_art.rs"]
    mod icon_art;

    const SIZES: [usize; 4] = [16, 32, 48, 256];

    pub fn embed_icon() {
        if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
            return;
        }
        let images = SIZES.map(|size| (size, icon_art::render(size)));
        let out_dir = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
        let path = Path::new(&out_dir).join("snake.ico");
        fs::write(&path, ico::encode(&images)).expect("write snake.ico");
        winresource::WindowsResource::new()
            .set_icon(&path.to_string_lossy())
            .compile()
            .expect("embed the icon in snake.exe");
    }
}
