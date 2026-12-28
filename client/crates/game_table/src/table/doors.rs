//! What a Room on the battlefield shows of its doors: each locked half is dimmed and wears a
//! large keyhole, as in MTG Arena (`0f6xcsv1cA8` 43:00). As a door is unlocked its half lights up
//! once while the dimming and the keyhole fade (`0f6xcsv1cA8` 43:02), and as an effect locks one
//! they fade in with no light. Both tiers light the half. Enhanced adds a glow around it, and reduced
//! motion keeps only the fade.
//!
//! These are records over the card, not a part of its picture, so that they can fade. The marks
//! lie on the scan as it prints the halves: upright, with the left half below the right one, each
//! on its side. An untapped Room lies on its side (`rows::sideways`), which puts the left half at
//! the left.

use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Affine3A, Quat, Vec2};
use kit_base::atlas::Tier;
use kit_base::data::light::{Doors as Tuning, Own};
use kit_frame::frame::{Band, Draw, FrameBuilder, PaintBand, Sprite, sprites};
use kit_fx::effects::edge::with_opacity;
use vellum_protocol::protocol::{DoorSide, DoorsView};

use super::Look;

/// How one slot's doors were last drawn: whether each was locked, the left one first, and since
/// when, in nanoseconds since the client started.
type Drawn = Option<[(bool, u64); 2]>;

/// For each slot, when its doors last changed. Drawing reads the table without changing it, so
/// the times are kept in cells, as `own::Fights` keeps its own, and two tables are equal whatever
/// they hold.
#[derive(Clone, Debug)]
pub(super) struct Doors(Vec<Cell<Drawn>>);

/// How one door is drawn in this frame, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Shown {
    /// How far its half is dimmed and its keyhole shows.
    locked: f32,
    /// How bright the light on it is.
    lit: f32,
}

impl Doors {
    /// Room for `slots` slots, so that no frame allocates.
    pub(super) fn with_capacity(slots: usize) -> Self {
        Self(vec![Cell::new(None); slots])
    }

    /// How the doors of the Room in `slot` are drawn at `now`, where `locked` says which are
    /// locked, and whether either is still changing. A Room first drawn shows its doors as they
    /// are.
    fn at(&self, slot: usize, locked: [bool; 2], now: u64, fade_ms: f32) -> ([Shown; 2], bool) {
        let settled = locked.map(|locked| (locked, None));
        let since = self.0.get(slot).map_or(settled, |cell| {
            let was = cell.get();
            let mut times = [(false, 0); 2];
            let mut since = settled;
            for (door, &locked) in locked.iter().enumerate() {
                let at = match was.map(|was| was[door]) {
                    // Long enough ago that nothing fades.
                    None => 0,
                    Some((before, at)) if before == locked => at,
                    Some(_) => now.max(1),
                };
                times[door] = (locked, at);
                since[door].1 = (at > 0).then_some(at);
            }
            cell.set(Some(times));
            since
        });
        let mut changing = false;
        let shown = since.map(|(locked, since)| {
            #[expect(
                clippy::cast_precision_loss,
                reason = "an age in nanoseconds; a fade of a second fits an f32 well enough"
            )]
            let share = since.map_or(1.0, |since| {
                now.saturating_sub(since) as f32 / (fade_ms * 1e6)
            });
            if share >= 1.0 {
                return Shown {
                    locked: f32::from(u8::from(locked)),
                    lit: 0.0,
                };
            }
            changing = true;
            if locked {
                Shown {
                    locked: share,
                    lit: 0.0,
                }
            } else {
                Shown {
                    locked: 1.0 - share,
                    lit: (PI * share).sin(),
                }
            }
        });
        (shown, changing)
    }

    /// The slot holds no Room drawn in this frame.
    pub(super) fn forget(&self, slot: usize) {
        if let Some(cell) = self.0.get(slot) {
            cell.set(None);
        }
    }
}

impl PartialEq for Doors {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// The middle of the half with the door `side` on a card lying upright, as shares of the card's
/// width and height from its middle, x to the right and y up.
#[must_use]
pub fn half_middle(side: DoorSide, tuning: &Tuning) -> Vec2 {
    match side {
        DoorSide::Left => tuning.left,
        DoorSide::Right => tuning.right,
    }
}

/// Writes the marks of the doors of the Room in `slot`, drawn as `look`, with the keyhole from
/// `keyhole`, once the atlas holds it.
pub(super) fn write(
    (doors, slot, view): (&Doors, usize, Option<&DoorsView>),
    (look, own): (&Look, &Own),
    keyhole: Option<Sprite>,
    (now, band): (u64, PaintBand),
    builder: &mut FrameBuilder,
) {
    let Some(view) = view else {
        doors.forget(slot);
        return;
    };
    let tuning = &own.doors;
    let locked = [&view.left, &view.right].map(|door| !door.unlocked);
    let (shown, changing) = doors.at(slot, locked, now, tuning.fade_ms);
    let opacity = look.pose.opacity.clamp(0.0, 1.0);
    if opacity <= 0.0 {
        return;
    }
    let card = builder.card();
    let marks = band.records(Band::TableMarks);
    let place = |at: Vec2, size: Vec2, turn: f32| {
        look.pose.upward()
            * Affine3A::from_scale_rotation_translation(
                size.extend(1.0),
                Quat::from_rotation_z(turn),
                at.extend(own.lift),
            )
    };
    for (side, shown) in [DoorSide::Left, DoorSide::Right].into_iter().zip(shown) {
        let middle = half_middle(side, tuning) * card;
        let size = tuning.size * card;
        let panel = |color: [u8; 4], strength: f32| {
            let tint = with_opacity(color, strength * opacity);
            let radius = tuning.radius * card.x;
            Draw::panel(place(middle, size, 0.0), tint, [0; 4], size, radius, 0.0)
        };
        if shown.locked > 0.0 {
            builder.draw(marks, panel(tuning.dim, shown.locked));
            if let Some(sprite) = keyhole {
                // The text of a half runs up the scan, so its top is at the scan's left.
                let at = middle + Vec2::new(tuning.keyhole_at * card.x, 0.0);
                let across = Vec2::splat(tuning.keyhole * card.x);
                let tint = with_opacity(tuning.keyhole_tint, shown.locked * opacity);
                builder.draw_over(
                    marks,
                    Draw::icon(place(at, across, FRAC_PI_2), tint, sprite),
                );
            }
        }
        if shown.lit > 0.0 && !builder.reduced_motion() {
            builder.draw(marks, panel(tuning.light, shown.lit));
            if builder.tier() != Tier::Enhanced {
                continue;
            }
            let glow = place(middle, size * tuning.glow, 0.0);
            let tint = with_opacity(tuning.light, shown.lit * opacity);
            builder.draw_tier_only(
                band.records(Band::Glows),
                Draw::glow(glow, tint, sprites::DISC, 0.0),
            );
        }
    }
    if changing {
        builder.animate_ambient();
    }
}

#[cfg(test)]
mod tests {
    use super::{Doors, Shown};

    /// A Room first drawn shows its doors as they are. One unlocked later fades and lights up
    /// once, one locked later fades in with no light, and the other door stays as it is.
    #[test]
    fn a_door_that_changes_fades_and_only_unlocking_lights_it() {
        const MS: u64 = 1_000_000;
        let doors = Doors::with_capacity(1);
        let at = |locked, now| doors.at(0, locked, now * MS, 300.0);
        let still = |locked| Shown { locked, lit: 0.0 };
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        assert_eq!(at([false, true], 5), ([still(0.0), still(1.0)], false));
        assert_eq!(at([false, false], 1000).0[1], still(1.0));
        let ([left, right], changing) = at([false, false], 1150);
        assert!(changing && left == still(0.0));
        assert!(near(right.locked, 0.5) && near(right.lit, 1.0));
        assert_eq!(at([false, false], 1300), ([still(0.0); 2], false));
        assert_eq!(at([true, false], 2000).0[0], still(0.0));
        let ([left, _], _) = at([true, false], 2150);
        assert!(near(left.locked, 0.5) && near(left.lit, 0.0));
        doors.forget(0);
        assert_eq!(at([true, true], 2160), ([still(1.0); 2], false));
    }
}
