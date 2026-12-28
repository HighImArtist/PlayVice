//! The compiled shaders a card keeps on this PC: how much they are, and clearing them. A game makes them again at
//! its next start, so nothing is lost but the time that takes. In a card's data folder they are `cache/pipelines`
//! and `cache/shaders`; on Linux the graphics driver's are in `data/<card>/shadercache` too. The rest of `cache`
//! (pictures, unpacked game data) are no shaders and stay.

use std::path::{Path, PathBuf};

/// One card's shaders, as Settings lists them.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    /// The card's folder in data/, and its name.
    pub folder: String,
    pub label: String,
    pub bytes: u64,
}

/// The folders a card's shaders are in: `folder` is the one its consoles share, `ids` are those consoles.
pub fn places(root: &Path, folder: &str, ids: &[&str]) -> Vec<PathBuf> {
    let data = root.join("data");
    let mut v = vec![data.join(folder).join("cache").join("pipelines"), data.join(folder).join("cache").join("shaders")];
    for id in ids {
        v.extend(["nvidia", "vkd3d"].iter().map(|d| data.join(id).join("shadercache").join(d)));
    }
    v
}

pub fn size(places: &[PathBuf]) -> u64 {
    places.iter().map(|p| crate::follow::size(p)).sum()
}

/// Deletes them. An empty `pipelines` stays: a card without any cache would get a copy of another card's pipelines
/// at its next Play (follow.rs), and what was cleared would be back.
pub fn clear(places: &[PathBuf]) -> std::io::Result<()> {
    for p in places {
        if std::fs::symlink_metadata(p).is_ok() {
            crate::store::remove_tree(p)?;
        }
        if p.ends_with("cache/pipelines") {
            std::fs::create_dir_all(p)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clearing_takes_the_shaders_and_nothing_else() {
        let root = std::env::temp_dir().join(format!("playvice-shaders-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let file = |p: &str| {
            let f = root.join("data").join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, [1u8; 100]).unwrap();
        };
        let gone = ["cnf-130/cache/pipelines/blobs/a", "cnf-130/cache/shaders/00/b", "cnf-130-s/shadercache/nvidia/GLCache/c"];
        let stay = [
            "cnf-130/cache/dstorage/data.bin",
            "cnf-130/cache/images/d",
            "cnf-130/data/7952987A/saves/e",
            "cnf-130/data/7952987A/settings.ini",
            "cnf-130/save-backups/f",
            "cnf-vodka/cache/pipelines/g",
        ];
        gone.iter().chain(&stay).for_each(|p| file(p));
        let v = places(&root, "cnf-130", &["cnf-130-s", "cnf-130-x"]);
        assert_eq!(size(&v), 300);
        clear(&v).unwrap();
        assert_eq!(size(&v), 0);
        assert!(gone.iter().all(|p| !root.join("data").join(p).exists()));
        assert!(stay.iter().all(|p| root.join("data").join(p).is_file()));
        // nothing of another card is copied in its place
        assert!(crate::follow::has_cache(&root.join("data/cnf-130")));
        // and once more, with nothing there
        clear(&v).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }
}
