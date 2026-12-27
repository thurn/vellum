//! The marks on a card whose scan has not arrived yet.
//!
//! Until the asset workers deliver a face's board-size layer (`Faces::board_layer_of`), the
//! table draws the card from layer 0, whose art box is a plain color gradient. A card the seat
//! can see that is in that state shows the spinner of the opponent's thinking indicator
//! (`game_art::art::spinner`) turning below any note in its art box, on a soft dark disc that
//! keeps it legible on a bright gradient, over a slow pale shimmer. A shimmer alone read as
//! abstract art rather than as loading. When the layer arrives, the scan replaces layer 0 at
//! once and the marks fade out over `fade_ms`. A card whose scan was there the first time the table drew it shows nothing and
//! costs one comparison. MTG Arena streams its art before a match, so the recordings never show
//! a card waiting for it (UI Conventions, "Not seen in Arena").
//!
//! The Enhanced tier draws the shimmer as `Vfx::ArtLoading`, whose band stands still under
//! Reduce Motion. The Baseline tier draws a soft glow over the art box that breathes between two
//! opacities, and holds the brighter one under Reduce Motion. Both tiers draw the same spinner,
//! which turns once in the thinking indicator's `turn_ms` and stands still under Reduce Motion.

use std::cell::Cell;
use std::f32::consts::TAU;

use glam::{Affine3A, Quat, Vec3};

use game_art::art::spinner;
use kit_base::atlas::Tier;
use kit_base::data::light::{ArtLoading, Own};
use kit_base::pose::Pose;
use kit_frame::frame::{Band, Draw, FrameBuilder, Sprite, Vfx, sprites};
use kit_fx::effects::edge::with_opacity;
use kit_fx::effects::vfx::{StateLoop, write_state_loop};

use vellum_protocol::protocol::ObjectView;

use super::badges::Badges;

/// Where one slot's card stands with its scan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Scan {
    /// Its scan was there when the table drew it, or it has finished fading.
    #[default]
    Shown,
    /// The table drew it without its scan in the last frame that drew it.
    Loading,
    /// Its scan arrived at this time, in nanoseconds since the client started.
    Arrived(u64),
}

/// For each slot, where its card stood with its scan in the last frame that drew it. Drawing
/// reads the table without changing it, so the states are kept in cells, as `own::Fights`
/// keeps its times. They are bookkeeping, not what the table shows, so two tables are equal
/// whatever they hold.
#[derive(Clone, Debug)]
pub(super) struct Loads(Vec<Cell<Scan>>);

impl Loads {
    /// Room for `slots` slots, so that no frame allocates.
    pub(super) fn with_capacity(slots: usize) -> Self {
        Self(vec![Cell::new(Scan::Shown); slots])
    }

    /// How strongly the card in `slot` shows the shimmer at `now`, from 0 to 1: fully while
    /// `loading`, and fading over `fade_ms` from the first frame its scan is there. A slot past
    /// the room reserved shows the shimmer only while it loads.
    fn strength(&self, slot: usize, loading: bool, now: u64, fade_ms: f32) -> f32 {
        let Some(cell) = self.0.get(slot) else {
            return f32::from(u8::from(loading));
        };
        if loading {
            cell.set(Scan::Loading);
            return 1.0;
        }
        let since = match cell.get() {
            Scan::Shown => return 0.0,
            Scan::Loading => {
                cell.set(Scan::Arrived(now));
                now
            }
            Scan::Arrived(since) => since,
        };
        #[expect(
            clippy::cast_precision_loss,
            reason = "an age in nanoseconds; a fade of a second fits an f32 well enough"
        )]
        let age_ms = now.saturating_sub(since) as f32 / 1e6;
        if age_ms >= fade_ms {
            cell.set(Scan::Shown);
            return 0.0;
        }
        1.0 - age_ms / fade_ms
    }
}

impl PartialEq for Loads {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Writes the shimmer and the spinner over the art box of the card in `slot`, posed at `pose`,
/// if its scan is `loading` or has only just arrived, in `band`, the band of marks on its card.
/// `badges` holds the spinner layers and the note on `shown`. The spinner turns once in `turn_ns`.
pub(super) fn write(
    (loads, slot, loading): (&Loads, usize, bool),
    (pose, own): (&Pose, &Own),
    (now, band): (u64, Band),
    (badges, shown, turn_ns): (&Badges, &ObjectView, f32),
    builder: &mut FrameBuilder,
) {
    let tuning = own.art_loading;
    let strength = loads.strength(slot, loading, now, tuning.fade_ms);
    let opacity = strength * pose.opacity.clamp(0.0, 1.0);
    if opacity <= 0.0 {
        return;
    }
    let card = builder.card();
    let size = tuning.size * card;
    let transform = pose.upward()
        * Affine3A::from_scale_rotation_translation(
            size.extend(1.0),
            Quat::IDENTITY,
            (tuning.at * card).extend(own.lift),
        );
    let reduced_motion = builder.reduced_motion();
    if builder.tier() == Tier::Enhanced {
        let fx = StateLoop {
            kind: Vfx::ArtLoading,
            band,
            seed: 0.0,
            now,
            aspect: size.y / size.x,
            tint: tuning.tint,
            opacity,
            reduced_motion,
        };
        write_state_loop(builder, transform, &fx);
    } else {
        let [low, high] = tuning.baseline_opacity.to_array();
        #[expect(
            clippy::cast_precision_loss,
            reason = "a time within one breath, a few seconds in milliseconds"
        )]
        let breath = if reduced_motion {
            1.0
        } else {
            let period_ns = (tuning.baseline_period_ms * 1e6) as u64;
            let phase = (now % period_ns.max(1)) as f32 / period_ns.max(1) as f32;
            0.5 - 0.5 * (TAU * phase).cos()
        };
        let glow = opacity * (low + (high - low) * breath);
        let tint = with_opacity([tuning.tint[0], tuning.tint[1], tuning.tint[2], 255], glow);
        builder.draw_tier_only(band, Draw::glow(transform, tint, sprites::DISC, 0.0));
        if !reduced_motion {
            builder.animate_ambient();
        }
    }
    if let Some(sprites) = badges.spinner() {
        let mut at = (tuning.at * card).extend(own.lift);
        // A note crosses the upper half of the art. Keep the top of the ring at the
        // art's centre so the disc cannot hide a chosen word while the scan loads.
        if badges.has_note(shown) {
            at.y -= tuning.spinner * card.x / 2.0;
        }
        write_spinner(
            (pose.upward(), at, &tuning),
            (sprites, opacity, turn_ns),
            (now, band),
            builder,
        );
    }
}

/// Writes the spinner centred at `at` on the card at `card`, at `opacity`: the dark disc, then
/// the spinner's track and arcs from `sprites`, each laid on the record before it. The arcs
/// make one turn in `turn_ns`, or stand still under Reduce Motion.
fn write_spinner(
    (card, at, tuning): (Affine3A, Vec3, &ArtLoading),
    (sprites, opacity, turn_ns): ([Sprite; 3], f32, f32),
    (now, band): (u64, Band),
    builder: &mut FrameBuilder,
) {
    let side = tuning.spinner * builder.card().x;
    let square = |side: f32, turn: f32| {
        card * Affine3A::from_scale_rotation_translation(
            Vec3::new(side, side, 1.0),
            Quat::from_rotation_z(-TAU * turn),
            at,
        )
    };
    let backing = with_opacity(tuning.backing, opacity);
    builder.draw(
        band,
        Draw::icon(
            square(side * tuning.backing_size, 0.0),
            backing,
            sprites::DISC,
        ),
    );
    let reduced_motion = builder.reduced_motion();
    #[expect(
        clippy::cast_precision_loss,
        reason = "a time within one turn, under a second in nanoseconds"
    )]
    let turns = if reduced_motion {
        0.0
    } else {
        let period = (turn_ns as u64).max(1);
        (now % period) as f32 / period as f32
    };
    for (layer, sprite) in spinner::CARD_LAYERS.iter().zip(sprites) {
        let turn = if layer.rotation == 0.0 { 0.0 } else { turns };
        let tint = with_opacity(layer.color, opacity);
        builder.draw_over(band, Draw::icon(square(side, turn), tint, sprite));
    }
    if !reduced_motion {
        builder.animate_ambient();
    }
}

#[cfg(test)]
mod tests {
    use super::Loads;

    const MS: u64 = 1_000_000;

    /// A card whose scan was there at once never shimmers; one that loads shimmers until its
    /// scan arrives and then fades out over the fade time.
    #[test]
    fn the_shimmer_shows_while_loading_and_fades_once_the_scan_is_there() {
        let loads = Loads::with_capacity(2);
        let near = |strength: f32, expected: f32| (strength - expected).abs() < 1e-3;
        assert!(near(loads.strength(0, false, 0, 300.0), 0.0));
        assert!(near(loads.strength(1, true, 0, 300.0), 1.0));
        assert!(near(loads.strength(1, true, 500 * MS, 300.0), 1.0));
        assert!(near(loads.strength(1, false, 1000 * MS, 300.0), 1.0));
        assert!(near(loads.strength(1, false, 1150 * MS, 300.0), 0.5));
        assert!(near(loads.strength(1, false, 1300 * MS, 300.0), 0.0));
        assert!(near(loads.strength(1, false, 1400 * MS, 300.0), 0.0));
    }
}
