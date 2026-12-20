//! The `.ico` file that `build.rs` puts inside `snake.exe`.

#[path = "../build/ico.rs"]
mod ico;
#[path = "../src/icon_art.rs"]
mod icon_art;

const SIZES: [usize; 4] = [16, 32, 48, 256];

fn u32_at(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize
}

#[test]
fn ico_lists_the_four_sizes() {
    let file = ico::encode(&SIZES.map(|s| (s, icon_art::render(s))));
    assert_eq!(file.len(), 285_478);
    assert_eq!(file[..6], [0, 0, 1, 0, 4, 0]);
    let expected = [
        (16, 1_128, 70),
        (32, 4_264, 1_198),
        (48, 9_640, 5_462),
        (0, 270_376, 15_102),
    ];
    for (i, (side, len, offset)) in expected.into_iter().enumerate() {
        let entry = 6 + 16 * i;
        assert_eq!(file[entry], side);
        assert_eq!(u32_at(&file, entry + 8), len);
        assert_eq!(u32_at(&file, entry + 12), offset);
    }
}

#[test]
fn drawing_has_the_expected_pixels() {
    let px = icon_art::render(256);
    let at = |x: usize, y: usize| -> [u8; 4] {
        let i = (y * 256 + x) * 4;
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    };
    assert_eq!(at(0, 0), [0, 0, 0, 0], "corner");
    assert_eq!(at(128, 10), [11, 14, 18, 255], "background");
    assert_eq!(at(64, 160), [26, 123, 74, 255], "tail");
    assert_eq!(at(156, 89), [138, 247, 171, 255], "near the head");
    assert_eq!(at(194, 184), [242, 64, 74, 255], "apple");
}

/// The bytes of every size are inside the executable that cargo has just built.
#[cfg(windows)]
#[test]
fn exe_contains_every_size() {
    let exe = std::fs::read(env!("CARGO_BIN_EXE_snake")).expect("read snake.exe");
    for size in SIZES {
        let dib = ico::dib(size, &icon_art::render(size));
        assert!(
            exe.windows(dib.len()).any(|w| w == dib),
            "{size} px image missing from snake.exe"
        );
    }
}
