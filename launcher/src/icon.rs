//! PlayVice's own picture: the striped sun over the sea on a dusk square. Drawn here, pixel by pixel (nothing of the
//! game's art), with no library, so that the build script can put it into the Windows program as its icon and the
//! window and a desktop shortcut can use the same one.

/// The picture as RGBA bytes, `size` pixels each way.
pub fn pixels(size: u32) -> Vec<u8> {
    let s = size as f32;
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    let horizon = s * 0.68;
    let (cx, cy, r) = (s * 0.5, s * 0.60, s * 0.30);
    let corner = s * 0.2;
    let lerp = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0));
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // rounded square
            let qx = (fx - s * 0.5).abs() - (s * 0.5 - corner);
            let qy = (fy - s * 0.5).abs() - (s * 0.5 - corner);
            let outside = qx.max(0.0).hypot(qy.max(0.0)) - corner;
            let alpha = (0.5 - outside).clamp(0.0, 1.0);
            let mut c = if fy < horizon {
                lerp([0x2c as f32, 0x0b as f32, 0x4d as f32], [0xff as f32, 0x6a as f32, 0x4a as f32], fy / horizon)
            } else {
                lerp([0x3c as f32, 0x10 as f32, 0x54 as f32], [0x0b as f32, 0x04 as f32, 0x14 as f32], (fy - horizon) / (s - horizon))
            };
            let d = (fx - cx).hypot(fy - cy);
            let stripe_from = cy - r * 0.25;
            let rel = (fy - stripe_from) / r;
            let gap = rel > 0.0 && ((fy - stripe_from) % (r * 0.2)) / (r * 0.2) < 0.15 + rel * 0.5;
            if d < r && fy < horizon && !gap {
                c = lerp([255.0, 228.0, 140.0], [255.0, 63.0, 142.0], (fy - (cy - r)) / (2.0 * r));
            }
            let below = (fy - horizon) / (s - horizon);
            if fy >= horizon && (fx - cx).abs() < r * (1.05 - 0.65 * below) && ((fy - horizon) / (s * 0.035)) as u32 % 2 == 0 {
                c = lerp(c, [255.0, 120.0, 140.0], 0.45);
            }
            px.extend([c[0] as u8, c[1] as u8, c[2] as u8, (alpha * 255.0) as u8]);
        }
    }
    px
}

/// The picture as a PNG file: uncompressed, so it needs no library.
pub fn png(size: u32) -> Vec<u8> {
    fn crc(data: &[u8]) -> u32 {
        let mut c = 0xFFFF_FFFFu32;
        for &b in data {
            c ^= b as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend((data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend(&body);
        out.extend(crc(&body).to_be_bytes());
    }
    let img = pixels(size);
    let row = size as usize * 4;
    let mut raw = Vec::with_capacity((row + 1) * size as usize);
    for line in img.chunks(row) {
        raw.push(0); // no filter
        raw.extend_from_slice(line);
    }
    // a zlib stream of stored blocks
    let mut z = vec![0x78, 0x01];
    let blocks = raw.chunks(65_535).count();
    for (i, block) in raw.chunks(65_535).enumerate() {
        z.push(u8::from(i + 1 == blocks));
        let len = block.len() as u16;
        z.extend(len.to_le_bytes());
        z.extend((!len).to_le_bytes());
        z.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend(((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend(size.to_be_bytes());
    ihdr.extend(size.to_be_bytes());
    ihdr.extend([8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// One picture of a Windows icon: `(what the group entry says of it: width and height, 0 for 256; its bytes)`.
/// Up to 48 pixels the form Windows has always read (a 32-bit bitmap, bottom row first, with an empty mask after
/// it), from there a PNG.
#[allow(dead_code)]
fn icon_image(size: u32) -> (u8, Vec<u8>) {
    if size >= 256 {
        return (0, png(size));
    }
    let rgba = pixels(size);
    let mut out = Vec::new();
    out.extend(40u32.to_le_bytes());
    out.extend((size as i32).to_le_bytes());
    out.extend((size as i32 * 2).to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(32u16.to_le_bytes());
    out.extend(0u32.to_le_bytes());
    out.extend((size * size * 4).to_le_bytes());
    out.extend([0u8; 16]);
    for y in (0..size as usize).rev() {
        for x in 0..size as usize {
            let p = &rgba[(y * size as usize + x) * 4..][..4];
            out.extend([p[2], p[1], p[0], p[3]]);
        }
    }
    out.extend(std::iter::repeat_n(0u8, (size as usize).div_ceil(32) * 4 * size as usize));
    (size as u8, out)
}

/// A Windows resource file (.res) with the picture as the program's icon in four sizes: what a linker takes beside
/// the program's own code. Written by hand, so the build needs no resource compiler.
#[allow(dead_code)]
pub fn windows_res() -> Vec<u8> {
    // one resource: its header (type and name as numbers), then its bytes, filled up to a multiple of four
    fn resource(out: &mut Vec<u8>, kind: u16, name: u16, flags: u16, data: &[u8]) {
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(32u32.to_le_bytes());
        out.extend([0xFF, 0xFF]);
        out.extend(kind.to_le_bytes());
        out.extend([0xFF, 0xFF]);
        out.extend(name.to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out.extend(flags.to_le_bytes());
        out.extend(0x0409u16.to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out.extend_from_slice(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    let mut out = Vec::new();
    // the empty first resource every .res file starts with
    resource(&mut out, 0, 0, 0, &[]);
    let sizes = [16u32, 32, 48, 256];
    let mut group = Vec::new();
    group.extend(0u16.to_le_bytes());
    group.extend(1u16.to_le_bytes());
    group.extend((sizes.len() as u16).to_le_bytes());
    for (i, size) in sizes.iter().enumerate() {
        let (side, data) = icon_image(*size);
        let id = i as u16 + 1;
        // RT_ICON
        resource(&mut out, 3, id, 0x1010, &data);
        group.extend([side, side, 0, 0]);
        group.extend(1u16.to_le_bytes());
        group.extend(32u16.to_le_bytes());
        group.extend((data.len() as u32).to_le_bytes());
        group.extend(id.to_le_bytes());
    }
    // RT_GROUP_ICON, the first one of a program is the picture Windows shows for it
    resource(&mut out, 14, 1, 0x1030, &group);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_resource_file_holds_four_pictures_and_their_group() {
        let res = windows_res();
        assert_eq!(res.len() % 4, 0);
        // the empty resource first: no bytes, a header of 32
        assert_eq!(res[..8], [0, 0, 0, 0, 32, 0, 0, 0]);
        let (mut at, mut kinds) = (0usize, Vec::new());
        while at < res.len() {
            let size = u32::from_le_bytes(res[at..at + 4].try_into().unwrap()) as usize;
            assert_eq!(u32::from_le_bytes(res[at + 4..at + 8].try_into().unwrap()), 32);
            kinds.push(u16::from_le_bytes(res[at + 10..at + 12].try_into().unwrap()));
            at += 32 + size.div_ceil(4) * 4;
        }
        assert_eq!(at, res.len());
        assert_eq!(kinds, [0, 3, 3, 3, 3, 14]);
        // a small picture: header, pixels and a mask of whole 32-bit rows
        let (side, small) = icon_image(16);
        assert_eq!((side, small.len()), (16, 40 + 16 * 16 * 4 + 4 * 16));
        assert_eq!(&icon_image(256).1[1..4], b"PNG");
        assert_eq!(&png(8)[1..4], b"PNG");
    }
}
