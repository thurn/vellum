//! The flare and rings behind the result's title, timed after MTG Arena's end-of-game display
//! (`VictoryMatchEndDisplayPrefab`; `UrGalw_f35w` at 51:13.0 for a victory and 38:07.0 for a
//! defeat).
//!
//! A thin flare flashes across the dimmed table, three concentric rings open out of it one after
//! another, and the title fades in at their middle. The flare and rings hold for about a second
//! and a half, then fade. Arena raises a spiked emblem where Vellum draws the rings, so that
//! Vellum shows no Wizards of the Coast mark. The tint is gold for a victory and violet for a
//! defeat. A draw and a stopped or stalled game show none.
//!
//! The Enhanced tier draws `Vfx::ResultBanner`. The Baseline tier draws one stretched burst
//! sprite and three ring sprites (no new texture) that open and fade over the same times.

use std::cell::Cell;

use glam::Vec2;
use kit_base::atlas::Tier;
use kit_base::data::effect::Vfx;
use kit_base::data::hud::ResultBanner;
use kit_base::geometry::Rect;
use kit_base::geometry::plane::ScreenPlane;
use kit_frame::frame::{Band, Draw, FrameBuilder, sprites};
use vellum_protocol::protocol::{OutcomeView, Side};

/// How long the banner lasts, in nanoseconds (the flare and rings are gone at 1.9 s).
pub const DURATION: u64 = 2_000_000_000;

/// The victory gold and the defeat violet.
const GOLD: [u8; 4] = [255, 196, 92, 255];
const VIOLET: [u8; 4] = [186, 92, 255, 255];

/// When the banner began, which the client sets as the result first shows.
#[derive(Debug, Default)]
pub struct ResultFx {
    since: Cell<Option<u64>>,
}

/// What the banner is drawn from in one frame.
pub struct Draws<'a> {
    pub plane: &'a ScreenPlane,
    /// The result's area, whose middle holds the title.
    pub area: Rect,
    pub window_width: f32,
    /// The banner's size (`hud.json`'s `result_banner`).
    pub tuning: ResultBanner,
    /// The outcome of a game that is over, as the table shows it.
    pub outcome: Option<&'a OutcomeView>,
    /// Whether the result is on screen, not put aside.
    pub shown: bool,
    pub now: u64,
}

/// The banner's tint for `outcome`: none unless one side won.
#[must_use]
pub fn tint_of(outcome: Option<&OutcomeView>) -> Option<[u8; 4]> {
    match outcome? {
        OutcomeView::Win {
            winner: Side::YOU, ..
        } => Some(GOLD),
        OutcomeView::Win { .. } => Some(VIOLET),
        _ => None,
    }
}

impl ResultFx {
    /// How far into the banner `now` is, or `None` when it is not playing.
    fn age(&self, over: bool, now: u64) -> Option<u64> {
        if !over {
            self.since.set(None);
            return None;
        }
        let since = self.since.get().unwrap_or(now);
        self.since.set(Some(since));
        Some(now.saturating_sub(since)).filter(|&age| age < DURATION)
    }

    /// Writes the banner for this frame, above the flat layer.
    pub fn write(&self, input: &Draws<'_>, builder: &mut FrameBuilder<'_>) {
        let tint = tint_of(input.outcome);
        let Some(age) = self.age(tint.is_some(), input.now) else {
            return;
        };
        let Some(tint) = tint.filter(|_| input.shown) else {
            return;
        };
        let width = input.window_width * input.tuning.width;
        let aspect = input.tuning.aspect;
        let centre = Vec2::new(
            input.area.x + input.area.width / 2.0,
            input.area.y + input.area.height / 2.0,
        );
        let place = |size: Vec2| {
            input.plane.layer_transform(Rect {
                x: centre.x - size.x / 2.0,
                y: centre.y - size.y / 2.0,
                width: size.x,
                height: size.y,
            })
        };
        #[expect(
            clippy::cast_precision_loss,
            reason = "an age under two seconds, in nanoseconds"
        )]
        let seconds = age as f32 / 1e9;
        if builder.tier() == Tier::Enhanced {
            let size = Vec2::new(width, width * aspect);
            builder.draw(
                Band::LayerCover,
                Draw::vfx(
                    place(size),
                    tint,
                    Vfx::ResultBanner,
                    [seconds, 1.0, 0.0, aspect],
                ),
            );
            return;
        }
        // Baseline: a flat burst that opens, then fades, on the times in `result_banner`.
        let open = (seconds / input.tuning.burst_open_s).min(1.0);
        let fade = 1.0
            - ((seconds - input.tuning.burst_fade_from_s) / input.tuning.burst_fade_s)
                .clamp(0.0, 1.0);
        let size = Vec2::new(
            width * open.max(f32::EPSILON),
            width * input.tuning.burst_height,
        );
        let mut flat = tint;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a share of a byte, clamped to 0 to 255"
        )]
        let alpha = (f32::from(tint[3]) * input.tuning.burst_opacity * fade).round() as u8;
        flat[3] = alpha;
        builder.draw(
            Band::LayerCover,
            Draw::glow(place(size), flat, sprites::BURST, 0.0),
        );
        // Three flat rings that open one after another, then fade with the burst.
        let tuning = &input.tuning;
        for (index, radius) in tuning.ring_radii.into_iter().enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "one of three rings")]
            let order = index as f32;
            let open = ((seconds - tuning.ring_start_s - tuning.ring_stagger_s * order)
                / tuning.ring_open_s)
                .clamp(0.0, 1.0);
            if open <= 0.0 {
                continue;
            }
            let eased = 1.0 - (1.0 - open) * (1.0 - open);
            let diameter =
                2.0 * radius * width * (tuning.ring_from + (1.0 - tuning.ring_from) * eased);
            let mut ring = tint;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a share of a byte, clamped to 0 to 255"
            )]
            let alpha =
                (f32::from(tint[3]) * tuning.burst_opacity * tuning.ring_opacity * fade * open)
                    .round() as u8;
            ring[3] = alpha;
            builder.draw(
                Band::LayerCover,
                Draw::glow(place(Vec2::splat(diameter)), ring, sprites::RING, 0.0),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vellum_protocol::protocol::LossReason;

    #[test]
    fn a_win_is_gold_and_a_loss_violet_and_a_draw_has_none() {
        let win = |winner| OutcomeView::Win {
            winner,
            reason: LossReason::Life,
            by: None,
        };
        assert_eq!(tint_of(Some(&win(Side::YOU))), Some(GOLD));
        assert_eq!(tint_of(Some(&win(Side::OPPONENT))), Some(VIOLET));
        assert_eq!(tint_of(Some(&OutcomeView::Draw)), None);
        assert_eq!(tint_of(None), None);
    }

    #[test]
    fn the_banner_starts_when_the_game_ends_and_is_over_after_its_duration() {
        let fx = ResultFx::default();
        assert_eq!(fx.age(false, 5), None);
        assert_eq!(fx.age(true, 1000), Some(0));
        assert_eq!(fx.age(true, 1500), Some(500));
        assert_eq!(fx.age(true, 1000 + DURATION), None);
        // A new game starts a new banner.
        assert_eq!(fx.age(false, 1000 + DURATION), None);
        assert_eq!(fx.age(true, 9_000_000_000), Some(0));
    }
}
