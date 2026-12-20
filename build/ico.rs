//! Writes the Windows `.ico` format, without dependencies.

const HEADER: usize = 6;
const ENTRY: usize = 16;
const DIB_HEADER: u32 = 40;

/// An `.ico` file with one 32-bit image per `(size, rgba)`. The pixels are RGBA, row by row from
/// the top; `size` is the side in pixels, from 1 to 256.
pub fn encode(images: &[(usize, Vec<u8>)]) -> Vec<u8> {
    debug_assert!(images.iter().all(|(size, _)| (1..=256).contains(size)));
    let mut out = Vec::new();
    push_u16(&mut out, 0); // reserved
    push_u16(&mut out, 1); // type: icon
    push_u16(&mut out, images.len() as u16);
    let dibs: Vec<Vec<u8>> = images.iter().map(|(size, px)| dib(*size, px)).collect();
    let mut offset = HEADER + ENTRY * images.len();
    for ((size, _), dib) in images.iter().zip(&dibs) {
        let side = (size % 256) as u8; // 0 means 256
        out.extend_from_slice(&[side, side, 0, 0]);
        push_u16(&mut out, 1); // colour planes
        push_u16(&mut out, 32); // bits per pixel
        push_u32(&mut out, dib.len() as u32);
        push_u32(&mut out, offset as u32);
        offset += dib.len();
    }
    out.extend(dibs.concat());
    out
}

/// One image: header, BGRA rows from the bottom up, and the 1-bit mask of transparent pixels.
pub fn dib(size: usize, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    push_u32(&mut out, DIB_HEADER);
    push_u32(&mut out, size as u32);
    push_u32(&mut out, 2 * size as u32); // colour rows plus mask rows
    push_u16(&mut out, 1); // colour planes
    push_u16(&mut out, 32); // bits per pixel
    out.extend_from_slice(&[0; 24]); // no compression; the rest may be 0
    for row in rgba.chunks(size * 4).rev() {
        for px in row.chunks(4) {
            out.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
        }
    }
    for row in rgba.chunks(size * 4).rev() {
        let mut mask = vec![0u8; size.div_ceil(32) * 4];
        for (x, px) in row.chunks(4).enumerate() {
            if px[3] == 0 {
                mask[x / 8] |= 0x80 >> (x % 8);
            }
        }
        out.extend(mask);
    }
    out
}

fn push_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
