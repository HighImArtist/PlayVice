//! The graphics settings a build's makers start it with, in the place of PlayVice's choices and the player's own:
//! Settings, Graphics, AS ITS MAKERS SET IT. LarpCity and Vodka start with every option at `default`; Leila's
//! launcher writes values of its own. The settings from before are kept beside the file until UNDO puts them back.

use crate::larpini::{File, Opt};
use std::path::{Path, PathBuf};

/// Not graphics, or set for this screen and this player: left as they are (the beginning of a key).
const KEPT: &[&str] = &[
    "first_person",
    "weather_fix",
    "rain_fix",
    "language",
    "hud_",
    "hdr",
    "display_mode",
    "panel_",
    "menu_",
    "overlay_",
    "perf_alerts",
    "left_stick",
    "right_stick",
];

/// What the launcher of Leila 2.1.0 starts with (its config.rs: Options::default, the preset "medium"), as its
/// game_settings.rs and launch.rs give it to the engine: the nearest value the file lists. Its frame cap is none;
/// `frame_rate` is therefore the highest the file has (see `wanted`).
const LEILA: &[(&str, &str)] = &[
    ("resolution", "1920x1080"),
    ("upscaler_mode", "quality"),
    ("frame_generation", "off"),
    ("texture_detail", "full"),
    ("motion_blur", "off"),
    ("gamma", "15"),
    ("object_detail_distance", "1"),
    ("grass_lod", "0.5"),
    ("small_cull_threshold", "1"),
    ("decoration_texture_shift", "1"),
    ("texture_level_bias", "-0.5"),
    ("rt_dynamic_shadows", "on"),
    ("shadow_long_shadows", "off"),
    ("shadow_particle_shadows", "off"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("ssro_sample_count", "2"),
    ("water_reflection_res_x", "512"),
    ("water_reflection_res_y", "256"),
    ("water_reflection_ssr", "off"),
    ("tree_tessellation_enabled", "off"),
    ("damage_models_enabled", "on"),
    ("lens_flares_screen_res_div_exponent", "2"),
];

/// Who made a card's engine.
pub fn name(id: &str) -> &'static str {
    if id.starts_with("leila") {
        "Leila"
    } else if let Some(l) = crate::leila::of(id).or_else(|| crate::leila::of(&format!("{id}-s"))) {
        l.name
    } else {
        "LarpCity"
    }
}

/// What the settings page says of the button.
pub fn about(id: &str) -> &'static str {
    match name(id) {
        "Leila" => {
            "What Leila's own launcher starts with: its MEDIUM preset at 1920x1080, upscaling on quality, no frame generation and the highest frame cap. USE writes that over PlayVice's choices and yours, for Graphics and Quality. First person, the weather fix, HDR and the language stay as you have them."
        }
        "Vodka" => {
            "What Vodka's own launcher starts with: every option on DEFAULT, so the game's own picture and frame cap, DLSS where the card has it (else FSR) and no frame generation. USE sets that over PlayVice's choices and yours, for Graphics and Quality. First person, the weather fix, HDR and the language stay as you have them."
        }
        "Vodka Continued" | "VIctory Suspect" => {
            "What this build starts with by itself: every option on DEFAULT. Its own launcher also picks a preset for your card, which is not in here. USE sets that over PlayVice's choices and yours, for Graphics and Quality. First person, the weather fix, HDR and the language stay as you have them."
        }
        _ => {
            "What LarpCity starts with by itself: every option on DEFAULT, so the game's own picture and frame cap, DLSS where the card has it (else FSR) and no frame generation. USE sets that over PlayVice's choices and yours, for Graphics and Quality. First person, the weather fix, HDR and the language stay as you have them."
        }
    }
}

/// The value the makers start this option with; None for one that is not theirs to set.
fn wanted(id: &str, o: &Opt) -> Option<String> {
    if KEPT.iter().any(|k| o.key.starts_with(k)) {
        return None;
    }
    let own = if name(id) != "Leila" {
        None
    } else if o.key == "frame_rate" {
        o.values.iter().filter_map(|v| v.parse::<u32>().ok()).max().map(|n| n.to_string())
    } else {
        LEILA.iter().find(|(k, _)| *k == o.key).map(|(_, v)| v.to_string())
    };
    // a value this version does not list is left to the build
    Some(own.filter(|v| o.takes(v)).unwrap_or_else(|| "default".into()))
}

fn same(a: &str, b: &str) -> bool {
    let plain = |v: &str| if v.is_empty() { "default".to_string() } else { v.to_ascii_lowercase() };
    plain(a) == plain(b)
}

/// The options of this file that are not as the makers have them, with the value they have it at.
pub fn changes(id: &str, file: &File) -> Vec<(String, String)> {
    file.opts.iter().filter_map(|o| wanted(id, o).filter(|v| !same(v, &o.value)).map(|v| (o.key.clone(), v))).collect()
}

/// What a build that starts for the first time is given besides its engine's own defaults (`write_defaults`).
pub fn first(id: &str) -> Vec<(String, String)> {
    if name(id) != "Leila" {
        return Vec::new();
    }
    // (its engine's list of frame caps ends at 60)
    LEILA.iter().chain(&[("frame_rate", "60")]).map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

/// The settings from before, beside the file.
fn before(ini: &Path) -> PathBuf {
    ini.with_file_name("playvice-before.ini")
}

pub fn can_undo(ini: &Path) -> bool {
    before(ini).is_file()
}

/// Puts the file on the makers' settings and keeps the one from before. Gives how many options changed.
pub fn apply(id: &str, file: &mut File) -> Result<usize, String> {
    file.refresh()?;
    let list = changes(id, file);
    if list.is_empty() {
        return Ok(0);
    }
    let old = before(&file.path);
    file.make()?;
    std::fs::copy(&file.path, &old).map_err(|e| format!("{}: {e}", old.display()))?;
    // `default` is the player's choice now: PlayVice's own are not given again
    crate::layers::settle_defaults(&file.path, file.opts.iter().map(|o| o.key.clone()))?;
    file.set_all(&list)?;
    Ok(list.len())
}

/// Puts back what `apply` changed. An option that was set to something else since keeps that. Gives how many.
pub fn undo(id: &str, file: &mut File) -> Result<usize, String> {
    file.refresh()?;
    let at = before(&file.path);
    let old = File::load(&at).ok_or("the settings from before are not there any more")?;
    let list: Vec<(String, String)> = changes(id, &old)
        .into_iter()
        .filter(|(k, v)| file.get(k).is_some_and(|o| same(&o.value, v)))
        .filter_map(|(k, _)| {
            old.get(&k).map(|o| (k.clone(), if o.value.is_empty() { "default".into() } else { o.value.clone() }))
        })
        .collect();
    file.set_all(&list)?;
    std::fs::remove_file(&at).map_err(|e| format!("{}: {e}", at.display()))?;
    Ok(list.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(values: &str, key: &str, value: &str) -> String {
        format!("; {key}. What it does.\n; Values: {values}. Takes effect at once.\n{key} = {value}\n\n")
    }

    fn sample() -> String {
        [
            "[picture]\n\n".to_string(),
            option("default, 3840x2160, 1920x1080", "resolution", "3840x2160"),
            option("default, 30, 40, 60", "frame_rate", "40"),
            option("default, off, dlss, fsr", "upscaler", "dlss"),
            option("default, quality, balanced", "upscaler_mode", "balanced"),
            option("default, off, 2x", "frame_generation", "2x"),
            option("default, 0 to 30", "gamma", "default"),
            option("default, 400, 1000", "hdr_peak_brightness", "400"),
            "first_person = on\nweather_fix = on\nfilm_grain = off\n\n[untested]\n\n".to_string(),
            option("default, 0.25, 1, 2", "grass_lod", "2"),
            option("default, off, on", "rt_dynamic_shadows", "off"),
            option("default, low, high", "water_quality", "low"),
        ]
        .concat()
    }

    fn file(name: &str) -> (PathBuf, File) {
        let dir = std::env::temp_dir().join(format!("playvice-makers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings.ini"), sample()).unwrap();
        let f = File::load(&dir.join("settings.ini")).unwrap();
        (dir, f)
    }

    #[test]
    fn the_makers_settings_and_back() {
        for id in ["cnf-1-3-1-s", "cnf-vodka", "leila-x"] {
            let (dir, mut f) = file(id);
            assert!(!can_undo(&f.path));
            assert!(apply(id, &mut f).unwrap() > 5);
            let v = |f: &File, k: &str| f.get(k).unwrap().value.clone();
            // the player's own and the screen's
            assert_eq!(
                (v(&f, "first_person"), v(&f, "weather_fix"), v(&f, "hdr_peak_brightness")),
                ("on".into(), "on".into(), "400".into())
            );
            let got: Vec<String> = [
                "resolution",
                "frame_rate",
                "upscaler",
                "upscaler_mode",
                "frame_generation",
                "gamma",
                "film_grain",
                "grass_lod",
                "rt_dynamic_shadows",
                "water_quality",
            ]
            .map(|k| v(&f, k))
            .into();
            if id == "leila-x" {
                // grass_lod has no 0.5 in this file: left to the build
                assert_eq!(got, ["1920x1080", "60", "default", "quality", "off", "15", "default", "default", "on", "default"]);
            } else {
                assert!(got.iter().all(|x| x == "default"), "{got:?}");
            }
            // a second time changes nothing and keeps the settings from before
            assert_eq!(apply(id, &mut f).unwrap(), 0);
            // PlayVice's own choices do not come back at the next start
            assert!(crate::layers::write_defaults(&f.path, &[("frame_generation".into(), "2x".into())]).is_empty());
            // set after it: stays at an undo, and everything else is as it was
            f.set("water_quality", "high").unwrap();
            assert!(can_undo(&f.path));
            undo(id, &mut f).unwrap();
            assert_eq!(
                std::fs::read_to_string(&f.path).unwrap(),
                sample().replace("water_quality = low", "water_quality = high")
            );
            assert!(!can_undo(&f.path) && undo(id, &mut f).is_err());
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn a_first_start_of_leila_has_its_launchers_values_and_the_others_none() {
        assert!(first("cnf-vodka-s").is_empty() && first("cnf-rc").is_empty());
        let (dir, f) = file("first");
        let written = crate::layers::write_defaults(&f.path, &first("leila-s"));
        // only what is at default, a range among it
        assert_eq!(written, ["gamma"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
