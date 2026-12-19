//! The best score, kept between runs. A missing or damaged file counts as 0.

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn snake_best_load() -> u32;
    fn snake_best_save(best: u32);
}

#[cfg(not(target_arch = "wasm32"))]
/// Where the score is kept on desktop systems.
fn path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"))?;
    Some(base.join("snake").join("best.txt"))
}

/// The saved best score, or 0 if there is none.
#[cfg(target_arch = "wasm32")]
pub fn load() -> u32 {
    // SAFETY: `snake_best_load` is defined in web/index.html (task 5.2).
    unsafe { snake_best_load() }
}

/// The saved best score, or 0 if there is none.
#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> u32 {
    let Some(path) = path() else { return 0 };
    std::fs::read_to_string(path)
        .map(|text| parse(&text))
        .unwrap_or(0)
}

/// A number in the file; anything else counts as 0.
#[cfg(not(target_arch = "wasm32"))]
fn parse(text: &str) -> u32 {
    text.trim().parse().unwrap_or(0)
}

/// Saves the best score. A failure is reported and the game goes on.
#[cfg(target_arch = "wasm32")]
pub fn save(best: u32) {
    // SAFETY: `snake_best_save` is defined in web/index.html (task 5.2).
    unsafe { snake_best_save(best) }
}

/// Saves the best score. A failure is reported and the game goes on.
#[cfg(not(target_arch = "wasm32"))]
pub fn save(best: u32) {
    let Some(path) = path() else {
        eprintln!("snake: no folder to save the best score in");
        return;
    };
    if let Some(dir) = path.parent() {
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("snake: could not create {}: {e}", dir.display());
            return;
        }
    }
    if let Err(e) = std::fs::write(&path, best.to_string()) {
        eprintln!("snake: could not save {}: {e}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_counts_as_zero() {
        assert_eq!(parse("42\n"), 42);
        assert_eq!(parse("  7 "), 7);
        assert_eq!(parse("abc"), 0);
        assert_eq!(parse(""), 0);
        assert_eq!(parse("-3"), 0);
    }
}
