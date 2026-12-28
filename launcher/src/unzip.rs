//! Reading a zip file, as far as PlayVice needs it: the saves file Leila's launcher exports (saves.rs) and a mod's
//! package (mods.rs). Entries
//! that are stored or deflated, checked against their CRC; no zip64, no encryption, no archive in parts.
//! Nothing is written here: the caller decides what an entry's name may be and where its bytes go.

use std::io::Read;
use std::path::Path;

#[derive(Debug)]
pub struct Entry {
    /// The name as the file gives it, with `/` between folders; a folder's ends in one.
    pub name: String,
    pub bytes: Vec<u8>,
}

impl Entry {
    pub fn is_dir(&self) -> bool {
        self.name.ends_with('/')
    }
}

fn u16_at(b: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize)
}

fn u32_at(b: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// The entries of a zip file of at most `max_bytes`, holding at most `max_entries` and `max_bytes` when unpacked.
pub fn read(file: &Path, max_entries: usize, max_bytes: u64) -> Result<Vec<Entry>, String> {
    let size = std::fs::metadata(file).map_err(|e| e.to_string())?.len();
    if size > max_bytes {
        return Err("the file is too large".into());
    }
    entries(&std::fs::read(file).map_err(|e| e.to_string())?, max_entries, max_bytes)
}

fn entries(b: &[u8], max_entries: usize, max_bytes: u64) -> Result<Vec<Entry>, String> {
    let bad = || "it is not a zip file, or it is damaged".to_string();
    // the end record: in the last 22 bytes, or before a comment of at most 65535
    let end = (0..=b.len().saturating_sub(22)).rev().take(65_536).find(|&i| b[i..].starts_with(b"PK\x05\x06")).ok_or_else(bad)?;
    let (count, mut at) = (u16_at(b, end + 10).ok_or_else(bad)?, u32_at(b, end + 16).ok_or_else(bad)?);
    if count == 0xFFFF || at == 0xFFFF_FFFF {
        return Err("it is a zip64 file, which PlayVice does not read".into());
    }
    if count > max_entries {
        return Err("it holds too many entries".into());
    }
    let (mut out, mut total) = (Vec::with_capacity(count), 0u64);
    for _ in 0..count {
        if b.get(at..at + 4) != Some(b"PK\x01\x02") {
            return Err(bad());
        }
        let field16 = |o: usize| u16_at(b, at + o).ok_or_else(bad);
        let field32 = |o: usize| u32_at(b, at + o).ok_or_else(bad);
        let (flags, method, crc) = (field16(8)?, field16(10)?, field32(16)? as u32);
        let (packed, size, local) = (field32(20)?, field32(24)?, field32(42)?);
        let (name_len, extra_len, comment_len) = (field16(28)?, field16(30)?, field16(32)?);
        let name = String::from_utf8(b.get(at + 46..at + 46 + name_len).ok_or_else(bad)?.to_vec())
            .map_err(|_| "a name in it is not text".to_string())?;
        at += 46 + name_len + extra_len + comment_len;
        if flags & 1 != 0 {
            return Err("it is encrypted".into());
        }
        total += size as u64;
        if total > max_bytes {
            return Err("it holds too much".into());
        }
        // the entry's bytes: after its own header, whose name and extra field have lengths of their own
        if b.get(local..local + 4) != Some(b"PK\x03\x04") {
            return Err(bad());
        }
        let start = local + 30 + u16_at(b, local + 26).ok_or_else(bad)? + u16_at(b, local + 28).ok_or_else(bad)?;
        let data = b.get(start..start + packed).ok_or_else(bad)?;
        let bytes = match method {
            0 => data.to_vec(),
            8 => {
                let mut v = Vec::with_capacity(size);
                flate2::read::DeflateDecoder::new(data).take(size as u64 + 1).read_to_end(&mut v).map_err(|_| bad())?;
                v
            }
            m => return Err(format!("{name} is packed in a way PlayVice does not read (method {m})")),
        };
        let mut sum = flate2::Crc::new();
        sum.update(&bytes);
        if bytes.len() != size || sum.sum() != crc {
            return Err(format!("{name} in it is damaged"));
        }
        out.push(Entry { name, bytes });
    }
    Ok(out)
}

/// A zip file of the given entries, each deflated or stored, as a zip writer lays one out: for tests.
#[cfg(test)]
pub fn pack(entries: &[(&str, &[u8], bool)]) -> Vec<u8> {
    use std::io::Write;
    let (mut out, mut central) = (Vec::new(), Vec::new());
    for (name, bytes, deflate) in entries {
        let mut sum = flate2::Crc::new();
        sum.update(bytes);
        let packed = if *deflate {
            let mut e = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            e.write_all(bytes).unwrap();
            e.finish().unwrap()
        } else {
            bytes.to_vec()
        };
        let head = |sig: &[u8; 4], made_by: bool| {
            let mut h = sig.to_vec();
            if made_by {
                h.extend(20u16.to_le_bytes());
            }
            h.extend(20u16.to_le_bytes());
            h.extend(0u16.to_le_bytes());
            h.extend((if *deflate { 8u16 } else { 0 }).to_le_bytes());
            h.extend(0u32.to_le_bytes()); // time and date
            h.extend(sum.sum().to_le_bytes());
            h.extend((packed.len() as u32).to_le_bytes());
            h.extend((bytes.len() as u32).to_le_bytes());
            h.extend((name.len() as u16).to_le_bytes());
            h.extend(0u16.to_le_bytes()); // extra
            h
        };
        let local = out.len() as u32;
        out.extend(head(b"PK\x03\x04", false));
        out.extend(name.as_bytes());
        out.extend(&packed);
        central.extend(head(b"PK\x01\x02", true));
        central.extend([0u8; 2 + 2 + 2 + 4]); // comment, disk, internal and external attributes
        central.extend(local.to_le_bytes());
        central.extend(name.as_bytes());
    }
    let at = out.len() as u32;
    out.extend(&central);
    out.extend(b"PK\x05\x06");
    out.extend([0u8; 4]);
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((central.len() as u32).to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zip_files_entries_are_read_and_checked() {
        let big = vec![7u8; 200_000];
        let zip =
            pack(&[("mark.txt", b"one\n", true), ("a/", b"", false), ("a/b/blob", &big, true), ("a/plain", b"stored", false)]);
        let got = entries(&zip, 100, 1 << 20).unwrap();
        assert_eq!(got.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["mark.txt", "a/", "a/b/blob", "a/plain"]);
        assert!(got[1].is_dir() && !got[2].is_dir());
        assert_eq!(
            (got[0].bytes.as_slice(), got[2].bytes.len(), got[3].bytes.as_slice()),
            (&b"one\n"[..], 200_000, &b"stored"[..])
        );
        assert!(zip.len() < 10_000, "the large entry was deflated");
        // the limits, and a file that is not one
        assert!(entries(&zip, 3, 1 << 20).is_err());
        assert!(entries(&zip, 100, 1000).is_err());
        assert!(entries(b"not a zip file at all, only some text", 100, 1000).is_err());
        assert!(entries(&zip[..zip.len() - 30], 100, 1 << 20).is_err());
        // a byte of an entry changed: its CRC no longer fits
        let mut broken = zip.clone();
        let at = broken.windows(6).position(|w| w == b"stored").unwrap();
        broken[at] ^= 1;
        assert!(entries(&broken, 100, 1 << 20).unwrap_err().contains("a/plain"));
    }
}
