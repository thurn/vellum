//! How a flipped coin is tossed. As Arena's does, it rises straight up from the middle of the
//! table, turning fast, and falls back to the same spot with a flare. The banner that says who won
//! the flip then takes its place, so nobody reads the result before the coin has landed.

use std::f32::consts::TAU;

use game_play::notice::Announced;
use game_table::table::HudAnchor;
use glam::Vec2;
use kit_base::tokens::{ratio, size};
use kit_frame::frame::Anchor;
use kit_ui::layout::FloatLook;

use super::{opacity, progress};

/// How a tossed coin is drawn at one moment.
pub(super) struct Toss {
    /// How far it is from where it lands.
    pub offset: Vec2,
    /// How wide and high its face looks as it turns, against a coin lying flat.
    pub turned: Vec2,
    pub look: FloatLook,
}

/// The coin of `announced` at `now`, smaller in a `compact` window.
pub(super) fn toss(announced: &Announced, compact: bool, now: u64) -> Toss {
    let units = if compact {
        ratio::DIE_COMPACT_SCALE
    } else {
        1.0
    };
    let through = progress(announced, now);
    let thrown = (through / ratio::COIN_LANDS_AT).min(1.0);
    // It rises and falls as a thrown thing does, slowest at the top.
    let height = 1.0 - (2.0 * thrown - 1.0).powi(2);
    let turned = (TAU * ratio::COIN_TURNS * thrown).cos().abs();
    // Once down it swells and fades as its banner appears.
    let gone = told(announced, now);
    Toss {
        offset: Vec2::NEG_Y * (ratio::COIN_RISE * size::TOSSED_COIN * units * height),
        turned: Vec2::new(turned.max(ratio::OPENING_COIN_EDGE_SCALE), 1.0),
        look: FloatLook {
            opacity: opacity(announced, now).min(1.0 - gone),
            scale: units * (1.0 + ratio::COIN_SWELL * height.max(gone)),
            ..FloatLook::default()
        },
    }
}

/// How far the banner of `announced` has faded in at `now`: not at all until its coin has landed.
pub(super) fn told(announced: &Announced, now: u64) -> f32 {
    ((progress(announced, now) - ratio::COIN_LANDS_AT) / ratio::COIN_FLARES_FOR).clamp(0.0, 1.0)
}

/// Where a coin is tossed and its banner then stands, moved by `offset`: the middle of the table,
/// or just above it in a banded layout.
pub(super) fn anchor(banded: bool, offset: Vec2) -> Anchor {
    let (to, own) = if banded {
        (Vec2::new(0.5, 0.0), Vec2::new(0.5, 1.0))
    } else {
        (Vec2::splat(0.5), Vec2::splat(0.5))
    };
    HudAnchor::Middle.at(to, own, offset)
}
