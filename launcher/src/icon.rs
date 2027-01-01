//! PlayVice's own picture: a cassette with a Play sign between its reels, on a warm red square. Drawn
//! here, pixel by pixel (nothing of the game's art), with no library, so that the build script can put it into the
//! Windows program as its icon and the window and a desktop shortcut can use the same one.

type Rgb = [f32; 3];

fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0))
}

/// The picture's colour at a place (0 to 1 each way), none outside its rounded square.
fn at(x: f32, y: f32) -> Option<Rgb> {
    let corner = 0.21;
    let (qx, qy) = ((x - 0.5).abs() - (0.5 - corner), (y - 0.5).abs() - (0.5 - corner));
    if qx.max(0.0).hypot(qy.max(0.0)) > corner {
        return None;
    }
    let inside = |x0: f32, y0: f32, x1: f32, y1: f32, r: f32| {
        let (mx, my) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (qx, qy) = ((x - mx).abs() - ((x1 - x0) * 0.5 - r), (y - my).abs() - ((y1 - y0) * 0.5 - r));
        qx.max(0.0).hypot(qy.max(0.0)) <= r && qx.max(qy) <= r
    };
    let cream = [246.0, 236.0, 214.0];
    let dark = [30.0, 26.0, 27.0];
    // the cassette: its shell, a strip of paper along the top, the two reels and the Play sign between them
    if inside(0.10, 0.23, 0.90, 0.77, 0.06) {
        if inside(0.16, 0.285, 0.84, 0.37, 0.015) {
            return Some(cream);
        }
        for cx in [0.295, 0.705] {
            let d = (x - cx).hypot(y - 0.53);
            if d < 0.115 {
                // six teeth in the hub
                let a = (y - 0.53).atan2(x - cx) / std::f32::consts::TAU * 6.0;
                let tooth = (a - a.round()).abs() < 0.17 && d > 0.032;
                return Some(if d > 0.072 || tooth { cream } else { dark });
            }
        }
        let (px, py) = (x - 0.50, (y - 0.53).abs());
        if px > -0.062 && px < 0.082 && py < 0.088 * (0.082 - px) / 0.144 {
            return Some([255.0, 181.0, 74.0]);
        }
        // the thick edge at its foot
        let lean = (0.77 - y) * 0.35;
        if y > 0.685 && x > 0.25 + lean && x < 0.75 - lean {
            return Some([74.0, 66.0, 66.0]);
        }
        return Some(lerp([62.0, 55.0, 56.0], dark, (y - 0.23) / 0.30));
    }
    // its shadow, and the ground
    let ground = lerp([238.0, 106.0, 58.0], [176.0, 54.0, 24.0], y);
    Some(if inside(0.10, 0.26, 0.90, 0.81, 0.06) { lerp(ground, [60.0, 14.0, 6.0], 0.45) } else { ground })
}

/// The picture as RGBA bytes, `size` pixels each way: each pixel the middle of sixteen places in it.
pub fn pixels(size: u32) -> Vec<u8> {
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (mut sum, mut hit) = ([0.0f32; 3], 0.0f32);
            for k in 0..16u32 {
                let place = |n: u32, sub: u32| (n as f32 + (sub as f32 + 0.5) / 4.0) / size as f32;
                if let Some(c) = at(place(x, k % 4), place(y, k / 4)) {
                    sum = [0, 1, 2].map(|i| sum[i] + c[i]);
                    hit += 1.0;
                }
            }
            let c = sum.map(|v| (v / hit.max(1.0)) as u8);
            px.extend([c[0], c[1], c[2], (hit / 16.0 * 255.0) as u8]);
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
        while !out.len().is_multiple_of(4) {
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
