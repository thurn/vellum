//! Shared flat-layer and manual-table tuning.

use serde::Deserialize;

use super::tuning::{nonnegative, positive, positive_fraction};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Flat {
    #[serde(deserialize_with = "nonnegative")]
    pub transition_ms: f32,
    pub browser_motion_ms: u32,
    /// How long a chooser face takes to grow or shrink when the pointer moves.
    #[serde(default, deserialize_with = "nonnegative")]
    pub way_hover_ms: f32,
    #[serde(deserialize_with = "nonnegative")]
    pub menu_edge: f32,
    pub tooltip: Tooltip,
    pub badge: Badge,
    pub speed: Speed,
}

/// The badge of a player designation such as the monarch (`game_hud::hud::badges`).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Badge {
    /// How long the badge takes to glide to the other player's half when its holder changes.
    #[serde(deserialize_with = "nonnegative")]
    pub glide_ms: f32,
    /// How long a badge that appears where there was none takes to grow in and fade in.
    #[serde(deserialize_with = "nonnegative")]
    pub appear_ms: f32,
    /// The scale an appearing badge grows from.
    #[serde(deserialize_with = "positive_fraction")]
    pub appear_scale: f32,
    /// The height of the crown, as a share of the badge's.
    #[serde(deserialize_with = "positive_fraction")]
    pub crown: f32,
}

/// The chevrons beside a player's speed.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Speed {
    /// How much larger than it rests a chevron that fills arrives.
    #[serde(deserialize_with = "positive")]
    pub flash_scale: f32,
    /// How long the glow behind the filled chevrons takes to run to the tip and start again.
    #[serde(deserialize_with = "positive")]
    pub pulse_ms: f32,
    /// The share of that time one chevron is lit for.
    #[serde(deserialize_with = "positive_fraction")]
    pub pulse_lit: f32,
    /// The glow's opacity at its brightest.
    #[serde(deserialize_with = "positive_fraction")]
    pub pulse_opacity: f32,
    /// The glow's width, as a multiple of the chevrons', and its height, of their step.
    #[serde(deserialize_with = "positive")]
    pub pulse_width: f32,
    #[serde(deserialize_with = "positive")]
    pub pulse_height: f32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tooltip {
    pub delay_ms: u32,
    #[serde(deserialize_with = "nonnegative")]
    pub fade_ms: f32,
    #[serde(deserialize_with = "nonnegative")]
    pub gap: f32,
}

impl Flat {
    /// The bundled tuning for standalone toolkit callers.
    #[must_use]
    pub fn shipped() -> Self {
        super::tuning::read(
            "flat.json",
            include_str!("../../../../../data/client/flat.json"),
        )
        .expect("bundled flat-layer tuning")
    }
}

impl Tooltip {
    /// The wait before a resting pointer reveals a tooltip, on the frame clock.
    #[must_use]
    pub const fn delay_ns(self) -> u64 {
        self.delay_ms as u64 * 1_000_000
    }
}
