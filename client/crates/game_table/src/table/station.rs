//! The field round a permanent whose station ability is on the stack, as MTG Arena draws it from
//! the activation until the ability leaves the stack (`T3rHEyTB-xw` 5:20.3 to 5:33.1,
//! `lD1ugQMKlDo` 1:04:13 to 1:04:16.5). The sheets it opens with and the flash it ends in are the
//! `station-unfold` and `station-fill` effects.

use std::cell::Cell;

use glam::{Affine3A, Quat, Vec2, Vec3};
use kit_base::atlas::Tier;
use kit_base::data::light::Own;
use kit_base::tokens::color;
use kit_frame::frame::vfx::STATION_FIELD_PAD;
use kit_frame::frame::{Band, Draw, FrameBuilder, PaintBand, Vfx, sprites};
use kit_fx::effects::edge::with_opacity;
use kit_fx::effects::vfx::{StateLoop, write_state_loop};

use super::Look;

/// How long the field takes to fade once no station ability is left, in nanoseconds.
const FADE_NS: u64 = 300_000_000;
/// How far into the shader's period its ring leaves the card (`fx/station.wgsl`), so that the
/// first ring leaves as the field appears.
const RING_NS: u64 = 1_000_000_000;

/// Where one slot's field stands. The times are in nanoseconds since the client started.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Lit {
    #[default]
    No,
    /// A station ability has waited since this time.
    Since(u64),
    /// The last one left at the second time.
    Fading(u64, u64),
}

/// How a field is drawn in this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Field {
    strength: f32,
    /// Nanoseconds since it appeared.
    age: u64,
}

/// For each slot, when its field came and went. Drawing reads the table without changing it, so
/// the times are kept in cells, as `own::Fights` keeps its own, and two tables are equal whatever
/// they hold.
#[derive(Clone, Debug)]
pub(super) struct Fields(Vec<Cell<Lit>>);

impl Fields {
    /// Room for `slots` slots, so that no frame allocates.
    pub(super) fn with_capacity(slots: usize) -> Self {
        Self(vec![Cell::new(Lit::No); slots])
    }

    /// The field of the permanent in `slot` at `now`, which is `lit` while a station ability of
    /// its own is on the stack.
    pub(super) fn at(&self, slot: usize, lit: bool, now: u64) -> Option<Field> {
        let cell = self.0.get(slot)?;
        let state = match (cell.get(), lit) {
            (Lit::No, false) => return None,
            (Lit::No, true) => Lit::Since(now),
            (Lit::Since(since) | Lit::Fading(since, _), true) => Lit::Since(since),
            (Lit::Since(since), false) => Lit::Fading(since, now),
            (fading @ Lit::Fading(..), false) => fading,
        };
        cell.set(state);
        match state {
            Lit::Fading(_, left) if now.saturating_sub(left) >= FADE_NS => {
                cell.set(Lit::No);
                None
            }
            Lit::Fading(since, left) => Some(Field {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "both are under a second in nanoseconds"
                )]
                strength: 1.0 - now.saturating_sub(left) as f32 / FADE_NS as f32,
                age: now.saturating_sub(since),
            }),
            Lit::Since(since) => Some(Field {
                strength: 1.0,
                age: now.saturating_sub(since),
            }),
            Lit::No => None,
        }
    }

    /// The slot holds no permanent drawn in this frame.
    pub(super) fn forget(&self, slot: usize) {
        if let Some(cell) = self.0.get(slot) {
            cell.set(Lit::No);
        }
    }
}

impl PartialEq for Fields {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Stands the permanent drawn as `look` in its field. The Baseline tier and reduced motion have
/// a still blue outline instead, which goes at once.
pub(super) fn write(
    field: Field,
    (look, own): (&Look, &Own),
    band: PaintBand,
    builder: &mut FrameBuilder,
) {
    let opacity = look.pose.opacity.clamp(0.0, 1.0) * field.strength;
    if opacity <= 0.0 {
        return;
    }
    let card = builder.card();
    let glows = band.records(Band::Glows);
    let place = |size: Vec2| {
        look.pose.upward()
            * Affine3A::from_scale_rotation_translation(
                size.extend(1.0),
                Quat::IDENTITY,
                Vec3::Z * own.lift,
            )
    };
    if builder.tier() != Tier::Enhanced || builder.reduced_motion() {
        if field.strength >= 1.0 {
            let half = card / 2.0 + Vec2::splat(own.away_outline * card.x);
            let tint = with_opacity(color::STATION, opacity);
            let transform = place(sprites::outline_size(half));
            builder.draw(glows, Draw::glow(transform, tint, sprites::OUTLINE, 0.0));
        }
        return;
    }
    let size = card + Vec2::splat(2.0 * STATION_FIELD_PAD * card.x);
    let fx = StateLoop {
        kind: Vfx::StationField,
        band: glows,
        seed: 0.0,
        now: field.age + RING_NS,
        aspect: size.y / size.x,
        tint: color::STATION,
        opacity,
        reduced_motion: builder.reduced_motion(),
    };
    write_state_loop(builder, place(size), &fx);
}

#[cfg(test)]
mod tests {
    use super::{FADE_NS, Fields};

    /// A field stays while any station ability waits, fades once the last has left, and is then
    /// gone.
    #[test]
    fn a_field_lasts_until_the_last_ability_leaves() {
        let fields = Fields::with_capacity(1);
        assert!(fields.at(0, false, 0).is_none());
        let strength = |lit, now| fields.at(0, lit, now).map(|field| field.strength);
        assert_eq!(strength(true, 10), Some(1.0));
        assert_eq!(strength(true, 5 * FADE_NS), Some(1.0));
        assert_eq!(strength(false, 6 * FADE_NS), Some(1.0));
        assert_eq!(strength(false, 6 * FADE_NS + FADE_NS / 2), Some(0.5));
        assert_eq!(strength(false, 7 * FADE_NS), None);
    }
}
