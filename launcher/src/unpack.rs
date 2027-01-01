//! Leila's engine, taken out of the one program her maker publishes (leila.exe): her launcher carries the engine and its
//! files inside itself, as they are, and writes them beside itself on its first start. PlayVice reads them from there
//! without starting it: `PlayVice --unpack-leila <leila.exe> <empty folder>`, which the build scripts run.
//!
//! In the program each file is a name and its bytes, and a table of these (address and length of the name, address and
//! length of the bytes) lies in its read-only data. The table is found by a name that is always in it.

use std::ops::Range;
use std::path::{Component, Path};

/// A name that is in the table of every release so far: Microsoft's Direct3D 12 runtime.
const KNOWN: &str = "D3D12/D3D12Core.dll";
/// What has to be among the files.
const ENGINE: &str = "leila.exe";
const ENTRY: usize = 32;

fn number(d: &[u8], at: usize, bytes: usize) -> Option<u64> {
    let part = d.get(at..at.checked_add(bytes)?)?;
    Some(part.iter().rev().fold(0, |n, b| n << 8 | u64::from(*b)))
}

/// Where a program's parts are in its file and in memory.
struct Parts {
    base: u64,
    /// Address (from `base`), place in the file, and length of each section.
    sections: Vec<(u64, usize, usize)>,
}

impl Parts {
    fn of(d: &[u8]) -> Option<Parts> {
        let pe = number(d, 0x3c, 4)? as usize;
        if d.get(pe..pe.checked_add(4)?)? != b"PE\0\0" || number(d, pe + 24, 2)? != 0x20b {
            return None;
        }
        let (count, optional) = (number(d, pe + 6, 2)? as usize, number(d, pe + 20, 2)? as usize);
        let sections = (0..count)
            .map(|i| {
                let at = pe + 24 + optional + 40 * i;
                let (size, address) = (number(d, at + 8, 4)?, number(d, at + 12, 4)?);
                let (stored, from) = (number(d, at + 16, 4)?, number(d, at + 20, 4)?);
                Some((address, from as usize, size.min(stored) as usize))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Parts { base: number(d, pe + 48, 8)?, sections })
    }

    fn address(&self, at: usize) -> Option<u64> {
        let (address, from, _) = self.sections.iter().find(|(_, from, len)| (*from..from + len).contains(&at))?;
        Some(self.base + address + (at - from) as u64)
    }

    /// The bytes an address and a length name: within one section, or none.
    fn bytes(&self, address: u64, len: u64) -> Option<Range<usize>> {
        let (rva, len) = (address.checked_sub(self.base)?, usize::try_from(len).ok()?);
        self.sections.iter().find_map(|(address, from, size)| {
            let into = usize::try_from(rva.checked_sub(*address)?).ok()?;
            (into < *size && len <= size - into).then(|| from + into..from + into + len)
        })
    }
}

/// A file's name that stays in the folder it is unpacked into.
fn plain(name: &str) -> bool {
    !name.contains(['\\', ':'])
        && name.bytes().all(|b| (0x20..0x7f).contains(&b))
        && Path::new(name).components().all(|c| matches!(c, Component::Normal(_)))
}

/// The files in the program: each name and where its bytes are.
fn files(d: &[u8]) -> Option<Vec<(&str, Range<usize>)>> {
    let parts = Parts::of(d)?;
    let entry = |at: usize| {
        let name = parts.bytes(number(d, at, 8)?, number(d, at + 8, 8)?).filter(|r| (1..200).contains(&r.len()))?;
        let name = std::str::from_utf8(d.get(name)?).ok().filter(|n| plain(n))?;
        let bytes = parts.bytes(number(d, at + 16, 8)?, number(d, at + 24, 8)?).filter(|r| r.end <= d.len())?;
        Some((name, bytes))
    };
    let find = |what: &[u8], from: usize| Some(from + d.get(from..)?.windows(what.len()).position(|w| w == what)?);
    let mut from = 0;
    while let Some(at) = find(KNOWN.as_bytes(), from) {
        from = at + 1;
        let Some(address) = parts.address(at) else { continue };
        let key = [address.to_le_bytes(), (KNOWN.len() as u64).to_le_bytes()].concat();
        let Some(mut first) = find(&key, 0) else { continue };
        while first >= ENTRY && entry(first - ENTRY).is_some() {
            first -= ENTRY;
        }
        let all: Vec<_> = (first..).step_by(ENTRY).map_while(entry).collect();
        if all.iter().any(|(name, _)| *name == ENGINE) {
            return Some(all);
        }
    }
    None
}

/// Writes the engine and its files from `program` into `dir`; how many there were.
pub fn leila(program: &Path, dir: &Path) -> Result<usize, String> {
    let d = std::fs::read(program).map_err(|e| format!("{}: {e}", program.display()))?;
    let all = files(&d).ok_or("this Leila is packed another way than PlayVice knows: wait for a newer PlayVice")?;
    for (name, bytes) in &all {
        let to = dir.join(name);
        let _ = to.parent().map(std::fs::create_dir_all);
        std::fs::write(&to, &d[bytes.clone()]).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok(all.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program with one section that has `list` in it, as Leila's has.
    fn program(list: &[(&str, &[u8])]) -> Vec<u8> {
        const AT: usize = 0x200;
        const BASE: u64 = 0x1_4000_0000;
        const RVA: u64 = 0x1000;
        let (mut body, mut table) = (b"something else".to_vec(), Vec::new());
        let mut put = |bytes: &[u8]| {
            let at = BASE + RVA + body.len() as u64;
            body.extend(bytes);
            [at, bytes.len() as u64]
        };
        for (name, bytes) in list {
            table.extend([put(name.as_bytes()), put(bytes)].concat());
        }
        body.extend([0; 16]);
        body.extend(table.iter().flat_map(|n: &u64| n.to_le_bytes()));
        body.extend([0; 40]);
        let mut d = vec![0; AT];
        let mut set = |at: usize, bytes: &[u8]| d[at..at + bytes.len()].copy_from_slice(bytes);
        set(0x3c, &0x80u32.to_le_bytes());
        set(0x80, b"PE\0\0");
        set(0x86, &1u16.to_le_bytes());
        set(0x94, &240u16.to_le_bytes());
        set(0x98, &0x20bu16.to_le_bytes());
        set(0xb0, &BASE.to_le_bytes());
        for (i, n) in [body.len() as u32, RVA as u32, body.len() as u32, AT as u32].iter().enumerate() {
            set(0x98 + 240 + 8 + 4 * i, &n.to_le_bytes());
        }
        d.extend(body);
        d
    }

    #[test]
    fn the_engine_comes_out_of_the_program_with_its_files() {
        let list: &[(&str, &[u8])] =
            &[("D3D12/D3D12Core.dll", b"runtime"), ("leila.exe", b"engine"), ("shader-replace/a.dxil", b"DXBC")];
        let d = program(list);
        let found = files(&d).unwrap();
        assert_eq!(found.iter().map(|(n, r)| (*n, &d[r.clone()])).collect::<Vec<_>>(), list);
        let dir = std::env::temp_dir().join(format!("playvice-unpack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("in.exe"), &d).unwrap();
        assert_eq!(leila(&dir.join("in.exe"), &dir.join("out")), Ok(3));
        assert_eq!(std::fs::read(dir.join("out/shader-replace/a.dxil")).unwrap(), b"DXBC");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn another_program_or_a_name_that_leaves_the_folder_gives_nothing() {
        assert!(files(b"").is_none() && files(&[0; 0x400]).is_none());
        // no engine in it; cut off in the middle
        assert!(files(&program(&[("D3D12/D3D12Core.dll", b"runtime")])).is_none());
        let d = program(&[("D3D12/D3D12Core.dll", b"runtime"), ("leila.exe", b"engine")]);
        assert!(files(&d[..d.len() - 60]).is_none());
        for bad in ["../leila.exe", "/etc/x", "C:/x", "a\\..\\b", "a/../../b"] {
            assert!(!plain(bad), "{bad}");
        }
        // such a name ends the list before the engine
        assert!(files(&program(&[("D3D12/D3D12Core.dll", b"runtime"), ("../x", b"x"), ("leila.exe", b"e")])).is_none());
    }
}
