//! What the window offers for the LarpCity cards beyond a plain start, kept in data/play.cfg:
//!
//! - for every LarpCity card: a preset for a weak graphics card, which costs picture (`cnf_weak=1`), and which button
//!   icons the game shows (`cnf_prompts=`);
//! - on Linux: larp's opt-in switch against card faults (`cnf_heaps=1`), and a PlayStation controller's touchpad
//!   click as larp's first-person key (`cnf_touchpad=`, on unless 0).
//!
//! The experimental builds (larp v1.2.0, v1.2.4 and v1.2.6 with our own changes) and their tick boxes were taken out
//! on 8 Dec 2026: in play they did not differ from larp's own release candidate.

/// The weak-card preset: larp's own performance preset (its menu, F10) as two variables, which win over the
/// player's settings file for as long as they are set and change nothing in it. Both cost picture: the render
/// size a third of the output's each way, and streamed textures two levels coarser.
pub const WEAK: [(&str, &str); 2] = [("LARP_UPSCALER_SCALE", "ultra performance"), ("LARP_TEXTURE_DETAIL", "2 levels down")];

/// The button icons the game shows (larp's LARP_PROMPTS). larp picks them once, a moment after it starts, from the
/// controllers Windows shows it then; under Proton a controller that is plugged in can be missing at that moment,
/// and the game then shows keyboard keys for the whole session. So AUTO is decided here, from what Linux itself
/// lists, and the other three are the player's word.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Prompts {
    #[default]
    Auto,
    PlayStation,
    Xbox,
    Keys,
}

/// A controller Linux lists: a PlayStation one (Sony's vendor id), or any other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pad {
    PlayStation,
    Other,
}

impl Prompts {
    pub const ALL: [Prompts; 4] = [Prompts::Auto, Prompts::PlayStation, Prompts::Xbox, Prompts::Keys];

    /// As data/play.cfg keeps it (`cnf_prompts=`).
    pub fn key(self) -> &'static str {
        match self {
            Prompts::Auto => "auto",
            Prompts::PlayStation => "playstation",
            Prompts::Xbox => "xbox",
            Prompts::Keys => "keys",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Prompts::Auto => "AUTO",
            Prompts::PlayStation => "PLAYSTATION",
            Prompts::Xbox => "XBOX",
            Prompts::Keys => "KEYBOARD",
        }
    }

    pub fn load(value: Option<&str>) -> Prompts {
        Prompts::ALL.into_iter().find(|p| Some(p.key()) == value).unwrap_or_default()
    }

    /// LARP_PROMPTS for a start: the player's word, and with AUTO what the controller Linux lists calls for (none
    /// listed: larp's own automatic choice, which is keyboard keys without a controller).
    pub fn value(self, pad: Option<Pad>) -> &'static str {
        match (self, pad) {
            (Prompts::Auto, Some(Pad::PlayStation)) => "playstation",
            (Prompts::Auto, Some(Pad::Other)) => "xbox",
            (p, _) => p.key(),
        }
    }
}

/// The controller Linux lists now, a PlayStation one before any other: the joystick devices of /sys/class/input
/// with their USB or Bluetooth vendor id (Sony's is 054c). None: no controller, or not Linux.
pub fn pad() -> Option<Pad> {
    let dir = std::fs::read_dir("/sys/class/input").ok()?;
    let vendors = dir
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("js"))
        .map(|e| std::fs::read_to_string(e.path().join("device/id/vendor")).unwrap_or_default());
    pad_of(vendors)
}

/// [`pad`]'s choice from the vendor ids of the joystick devices.
fn pad_of(vendors: impl Iterator<Item = String>) -> Option<Pad> {
    let mut found = None;
    for vendor in vendors {
        if vendor.trim().eq_ignore_ascii_case("054c") {
            return Some(Pad::PlayStation);
        }
        found = Some(Pad::Other);
    }
    found
}

/// larp's opt-in for Linux since its release candidate 2, off unless ticked: LARP_TITLE_TEXTURES_IN_HEAPS (its issue
/// 1181). Unset, larp says, nothing changes.
pub const HEAPS: (&str, &str) = ("LARP_TITLE_TEXTURES_IN_HEAPS", "1");
pub const HEAPS_ABOUT: &str = "larp's opt-in against card faults on Linux, only when ticked: the game's textures are placed in memory that stays mapped, so a read after the game has freed one no longer faults the card (NVIDIA's Xid 13 under Proton). It changes no cache, so it can be ticked on and off freely.";

pub const TOUCHPAD_ABOUT: &str = "A click on the touchpad of a DualSense or DualSense Edge switches between first and third person (larp's F7; the game's own build 1.0.2.1 only). While the game runs the touchpad no longer moves the mouse or clicks; after the game it does again.";

/// What a start of a LarpCity card is given of all this.
#[derive(Clone, Debug, Default)]
pub struct Start {
    /// The weak-card preset, for every LarpCity card.
    pub weak: bool,
    /// LARP_PROMPTS for every LarpCity card ([`Prompts::value`]); empty is larp's own automatic choice.
    pub prompts: String,
    /// larp's opt-in switch for Linux ([`HEAPS`]), for the v1.3.0 cards only.
    pub heaps: bool,
    /// On Linux: a PlayStation controller's touchpad click presses larp's first-person key (touchpad.rs).
    pub touchpad: bool,
    /// The layer's own frame counter, shown from the start: "" (off), "mini" or "medium" (its `LARP_PERF_OVERLAY`;
    /// F9 switches it in the game).
    pub panel: String,
    /// A build that starts for the first time gets its makers' settings (makers.rs) and none of PlayVice's choices.
    pub makers: bool,
    /// The data folders of the builds that start without mods (mods.rs).
    pub mods_off: std::collections::BTreeSet<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_icons_follow_the_controller_linux_lists() {
        let v = |ids: &[&str]| pad_of(ids.iter().map(|s| s.to_string()));
        assert_eq!(v(&[]), None);
        assert_eq!(v(&["054c\n"]), Some(Pad::PlayStation));
        assert_eq!(v(&["045e\n", "054C\n"]), Some(Pad::PlayStation));
        assert_eq!(v(&["045e\n"]), Some(Pad::Other));
        assert_eq!(Prompts::Auto.value(Some(Pad::PlayStation)), "playstation");
        assert_eq!(Prompts::Auto.value(Some(Pad::Other)), "xbox");
        assert_eq!(Prompts::Auto.value(None), "auto");
        // the player's word is kept whatever is plugged in
        assert_eq!(Prompts::Keys.value(Some(Pad::PlayStation)), "keys");
        assert_eq!(Prompts::Xbox.value(Some(Pad::PlayStation)), "xbox");
        assert_eq!(Prompts::PlayStation.value(None), "playstation");
        assert_eq!(Prompts::load(Some("playstation")), Prompts::PlayStation);
        assert_eq!(Prompts::load(Some("nonsense")), Prompts::Auto);
        assert_eq!(Prompts::load(None), Prompts::Auto);
    }
}
