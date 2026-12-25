//! The glow over a library while its owner scries, surveils or explores, and the burst when they
//! finish.
//!
//! In MTG Arena a symbol, pale blue wisps and a polar wave rise over the library while the
//! prompt is up, and end in a burst (`UrGalw_f35w` at 24:33.5 and 43:24.5). An explore shows a
//! compass rose in place of the scry's eye (`dozRqzCdFbc` at 30:04.5), and the rose fades in the
//! burst. The Enhanced tier
//! draws `Vfx::PileGlow` and `Vfx::PileGlowEnd`; the Baseline tier draws one pale halo while it lasts.
//! The prompt holds the library's top card in its tray (`Table::in_tray`) for exactly that long,
//! so the tray is the signal, and no script or protocol message is needed.

use std::cell::Cell;

use crate::table::MAX_SIDES;

use glam::{Affine3A, Quat, Vec2, Vec3};
use kit_base::atlas::Tier;
use kit_base::data::effect::Vfx;
use kit_base::data::light::PileGlowTuning;
use kit_base::pose::Pose;
use kit_frame::frame::{Band, Draw, FrameBuilder, sprites};
use kit_fx::effects::vfx::{StateLoop, write_styled_state_loop};

/// The symbol a library's glow shows over its top card. The number is the effect's style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PileSymbol {
    /// The eye of a scry, and of every other prompt without a symbol of its own.
    #[default]
    Eye = 0,
    /// The compass rose of an explore.
    Compass = 1,
}

/// Where a library's glow stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    Idle,
    /// The prompt is up, and shows this symbol.
    Up(PileSymbol),
    /// The prompt, which showed this symbol, ended at this time in nanoseconds.
    Ended(u64, PileSymbol),
}

/// The phase of the glow over each library, by `PileShown::index`. Drawing reads the table
/// without changing it, so the phases are kept in cells. They are bookkeeping, not what the
/// table shows, so two tables are equal whatever they hold.
#[derive(Clone, Debug, Default)]
pub(super) struct ScryGlow([Cell<Phase>; MAX_SIDES]);

impl PartialEq for ScryGlow {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl ScryGlow {
    /// Writes the glow over library `which` (its side's index, 0 for the viewer's or the shared one) whose top card
    /// lies as `top`, at `now`. `held` is the symbol of the prompt that holds that card in its
    /// tray, if one does.
    pub(super) fn write(
        &self,
        tuning: &PileGlowTuning,
        which: usize,
        (top, card): (Pose, Vec2),
        (held, now): (Option<PileSymbol>, u64),
        builder: &mut FrameBuilder,
    ) {
        let cell = &self.0[which];
        let phase = match (cell.get(), held) {
            (_, Some(symbol)) => Phase::Up(symbol),
            (Phase::Up(symbol), None) => Phase::Ended(now, symbol),
            (phase, None) => phase,
        };
        cell.set(phase);
        let size = card * (1.0 + 2.0 * tuning.pad);
        let square = Vec2::splat(size.x);
        let place = |size: Vec2| {
            top.upward()
                * Affine3A::from_scale_rotation_translation(
                    size.extend(1.0),
                    Quat::IDENTITY,
                    Vec3::Z * tuning.lift,
                )
        };
        let enhanced = builder.tier() == Tier::Enhanced;
        let aspect = 1.0;
        #[expect(clippy::cast_precision_loss, reason = "which is 0 or 1")]
        let seed = tuning.seed[0] + tuning.seed[1] * which as f32;
        match phase {
            Phase::Idle => {}
            Phase::Up(symbol) if enhanced => {
                let fx = StateLoop {
                    kind: Vfx::PileGlow,
                    band: Band::Glows,
                    seed,
                    now,
                    aspect,
                    tint: tuning.tint,
                    opacity: 1.0,
                    reduced_motion: builder.reduced_motion(),
                };
                write_styled_state_loop(builder, place(square), &fx, symbol as u8);
            }
            Phase::Up(_) => {
                let half = card / 2.0 * tuning.halo_reach;
                let transform = place(sprites::halo_size(half));
                builder.draw(
                    Band::Glows,
                    Draw::glow(transform, tuning.tint, sprites::HALO, 0.0),
                );
            }
            Phase::Ended(at, symbol) => {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "an age in nanoseconds; a second fits an f32's precision well enough"
                )]
                let progress = now.saturating_sub(at) as f32 / (tuning.end_ms * 1e6);
                if progress >= 1.0 {
                    cell.set(Phase::Idle);
                } else if enhanced {
                    let draw = Draw::vfx_styled(
                        place(square),
                        tuning.tint,
                        Vfx::PileGlowEnd,
                        symbol as u8,
                        [progress, 1.0, seed, aspect],
                    );
                    builder.draw(Band::Glows, draw);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit_frame::frame::{Frame, Material};

    fn tuning() -> PileGlowTuning {
        PileGlowTuning {
            pad: 0.6,
            end_ms: 650.0,
            lift: 2.0,
            tint: [130, 190, 255, 255],
            seed: [0.31, 0.4],
            halo_reach: 1.5,
        }
    }

    /// The kinds of `Vfx` the glow draws in one frame at `tier`.
    fn frame(glow: &ScryGlow, tier: Tier, held: bool, now: u64) -> (Vec<u16>, usize) {
        let frame = frame_with(glow, tier, held, now, false);
        let kinds = (frame.draws.iter())
            .filter(|draw| draw.material == Material::Vfx as u8)
            .map(|draw| draw.uv[0])
            .collect();
        let glows = (frame.draws.iter())
            .filter(|draw| draw.material == Material::Glow as u8)
            .count();
        (kinds, glows)
    }

    /// The frame the glow writes at `now`, with reduced motion on or off.
    fn frame_with(glow: &ScryGlow, tier: Tier, held: bool, now: u64, reduced: bool) -> Frame {
        let mut frame = Frame::with_capacity(8, 8, 8);
        frame.set_reduced_motion(reduced);
        let mut builder = FrameBuilder::new(&mut frame, tier, Vec2::new(63.0, 88.0));
        glow.write(
            &tuning(),
            0,
            (Pose::default(), Vec2::new(63.0, 88.0)),
            (held.then_some(PileSymbol::Eye), now),
            &mut builder,
        );
        builder.finish();
        frame
    }

    #[test]
    fn the_loop_lasts_as_long_as_the_prompt_and_the_burst_follows_it_once() {
        let glow = ScryGlow::default();
        let ms = 1_000_000;
        assert_eq!(frame(&glow, Tier::Enhanced, false, 0).0, Vec::<u16>::new());
        assert_eq!(
            frame(&glow, Tier::Enhanced, true, 10 * ms).0,
            [Vfx::PileGlow as u16]
        );
        assert_eq!(
            frame(&glow, Tier::Enhanced, true, 900 * ms).0,
            [Vfx::PileGlow as u16]
        );
        assert_eq!(
            frame(&glow, Tier::Enhanced, false, 1000 * ms).0,
            [Vfx::PileGlowEnd as u16]
        );
        assert_eq!(
            frame(&glow, Tier::Enhanced, false, 1300 * ms).0,
            [Vfx::PileGlowEnd as u16]
        );
        assert!(frame(&glow, Tier::Enhanced, false, 1700 * ms).0.is_empty());
        assert!(frame(&glow, Tier::Enhanced, false, 3000 * ms).0.is_empty());
    }

    #[test]
    fn baseline_draws_one_halo_while_the_prompt_is_up_and_no_burst() {
        let glow = ScryGlow::default();
        assert_eq!(frame(&glow, Tier::Baseline, true, 0), (vec![], 1));
        assert_eq!(frame(&glow, Tier::Baseline, false, 100), (vec![], 0));
    }

    #[test]
    fn the_loop_holds_still_under_reduced_motion() {
        let glow = ScryGlow::default();
        let ms = 1_000_000;
        let at = |now| {
            let frame = frame_with(&glow, Tier::Enhanced, true, now, true);
            assert!(!frame.ambient_motion, "no ambient ticks are requested");
            (frame.draws.iter())
                .filter(|draw| draw.material == Material::Vfx as u8)
                .map(|draw| draw.params.map(f32::to_bits))
                .collect::<Vec<_>>()
        };
        let (first, later) = (at(10 * ms), at(510 * ms));
        assert_eq!(first.len(), 1);
        assert_eq!(first, later, "the phase is the same at two times");
    }

    #[test]
    fn an_explores_compass_stays_through_the_burst_and_the_next_scry_shows_the_eye() {
        let glow = ScryGlow::default();
        let ms = 1_000_000;
        let drawn = |held, now| {
            let mut frame = Frame::with_capacity(8, 8, 8);
            let mut builder = FrameBuilder::new(&mut frame, Tier::Enhanced, Vec2::new(63.0, 88.0));
            let card = (Pose::default(), Vec2::new(63.0, 88.0));
            glow.write(&tuning(), 0, card, (held, now), &mut builder);
            builder.finish();
            (frame.draws.iter())
                .filter(|draw| draw.material == Material::Vfx as u8)
                .map(|draw| (draw.uv[0], draw.uv[3]))
                .collect::<Vec<_>>()
        };
        let (up, end) = (Vfx::PileGlow as u16, Vfx::PileGlowEnd as u16);
        assert_eq!(drawn(Some(PileSymbol::Compass), 10 * ms), [(up, 1)]);
        assert_eq!(drawn(None, 20 * ms), [(end, 1)]);
        assert_eq!(drawn(None, 300 * ms), [(end, 1)]);
        assert_eq!(drawn(Some(PileSymbol::Eye), 400 * ms), [(up, 0)]);
        assert_eq!(drawn(None, 500 * ms), [(end, 0)]);
    }
}
