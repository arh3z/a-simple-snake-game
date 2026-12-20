//! The window icon. The drawing itself is in `icon_art.rs`.

use macroquad::miniquad::conf::Icon;

use crate::icon_art::render;

/// The three sizes Windows asks for: 16, 32 and 64 pixels.
pub fn icon() -> Icon {
    let mut small = [0u8; 16 * 16 * 4];
    let mut medium = [0u8; 32 * 32 * 4];
    let mut big = [0u8; 64 * 64 * 4];
    small.copy_from_slice(&render(16));
    medium.copy_from_slice(&render(32));
    big.copy_from_slice(&render(64));
    Icon { small, medium, big }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon_art::{BG, FOOD, HEAD, TAIL};
    use crate::view::theme::{C_BG, C_FOOD, C_HEAD, C_TAIL};

    #[test]
    fn art_colours_match_the_theme() {
        for (art, theme) in [(BG, C_BG), (HEAD, C_HEAD), (TAIL, C_TAIL), (FOOD, C_FOOD)] {
            assert_eq!(art, [theme.r, theme.g, theme.b]);
        }
    }

    #[test]
    fn sizes_match_the_three_icons() {
        let i = icon();
        assert_eq!(i.small.len(), 16 * 16 * 4);
        assert_eq!(i.medium.len(), 32 * 32 * 4);
        assert_eq!(i.big.len(), 64 * 64 * 4);
    }

    #[test]
    fn corners_are_transparent_and_the_centre_is_opaque() {
        let px = render(32);
        assert_eq!(px[3], 0, "top-left corner");
        let centre = (16 * 32 + 16) * 4;
        assert_eq!(px[centre + 3], 255);
    }
}
