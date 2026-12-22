//! The water round an ability on the stack whose cost was a waterbend cost, as MTG Arena draws it
//! from the moment the cost is asked for until the ability resolves (`Z7v8MeRXmR0` 6:39.9 to
//! 6:44.0). The wave the ability leaves as it resolves is the `water-wave` effect.

use glam::{Affine3A, Quat, Vec2, Vec3};
use kit_base::atlas::Tier;
use kit_base::data::light::Own;
use kit_base::tokens::color;
use kit_frame::frame::vfx::WATER_RING_PAD;
use kit_frame::frame::{Band, FrameBuilder, PaintBand, Vfx};
use kit_fx::effects::vfx::{StateLoop, unit_hash, write_state_loop};

use super::Look;
use super::own::stack_rim;

/// Rings the stack item numbered `id`, drawn as `look`, with water. The Enhanced tier sweeps two
/// bands of water round it, and the Baseline tier gives it two breathing blue outlines.
pub(super) fn ring(
    id: usize,
    (look, own): (&Look, &Own),
    (now, band): (u64, PaintBand),
    builder: &mut FrameBuilder,
) {
    let opacity = look.pose.opacity.clamp(0.0, 1.0);
    if opacity <= 0.0 {
        return;
    }
    let glows = band.records(Band::Glows);
    if builder.tier() != Tier::Enhanced {
        stack_rim(color::WATER, (look, own), (now, glows, opacity), builder);
        return;
    }
    let card = builder.card();
    let size = card + Vec2::splat(2.0 * WATER_RING_PAD * card.x);
    let transform = look.pose.upward()
        * Affine3A::from_scale_rotation_translation(
            size.extend(1.0),
            Quat::IDENTITY,
            Vec3::Z * own.lift,
        );
    let fx = StateLoop {
        kind: Vfx::WaterRing,
        band: glows,
        seed: unit_hash(id, 5),
        now,
        aspect: size.y / size.x,
        tint: color::WATER,
        opacity,
        reduced_motion: builder.reduced_motion(),
    };
    write_state_loop(builder, transform, &fx);
}
