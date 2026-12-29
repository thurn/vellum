//! The Revealed Cards pile: the faces of the cards held up for both players to read (`showcase`),
//! fanned at the top left of the screen, or on the phone in the opponent's strip, the last
//! revealed on top and each earlier one's left edge showing, as the web interface's `fan`
//! (`ui/src/stage/revealed.ts`) lays them out. The pile is placed relative to the camera, so that
//! it keeps its size and place at any window shape. Each face is a second card element beside the
//! card's own, which lies where the table has it.

use glam::{Quat, Vec2, Vec3};
use vellum_protocol::protocol::{ObjectId, ObjectView, Side};

use super::look::Look;
use super::scene::{Table, face_of};
use crate::faces::Faces;
use crate::table::Place;
use kit_base::pose::{Curve, Interval, Pose, Segment, Shape};
use kit_base::tokens::{ratio, space};
use kit_frame::frame::{ElementId, FrameBuilder, REVEALED_FACE, Role, StateBits};
use kit_space::arrange::Pile;

impl Table {
    /// The public stop between a library and the draw. A paged opponent has only a badge,
    /// so use its column even when another opponent's board is in focus.
    #[must_use]
    pub fn reveal_pose(&self, side: Side) -> Pose {
        let camera = self.camera();
        let window = camera.window.size;
        let aspect = camera.data.card.width / camera.data.card.height;
        let (at, height) = if let Some(pager) = &self.layout().pager
            && side != Side::YOU
        {
            let badge = pager.badges[side];
            let height = (badge.width * ratio::PARLEY_BADGE_WIDTH / aspect)
                .min(window.height * ratio::PARLEY_BADGE_HEIGHT);
            let x = badge.centre().x;
            let y = badge.bottom() + pager.gap + height / 2.0;
            (
                Vec2::new(2.0 * x / window.width - 1.0, 1.0 - 2.0 * y / window.height),
                height / window.height,
            )
        } else {
            let pile = self.layout().region(side).piles[0];
            let height = ratio::PARLEY_HEIGHT
                .min(ratio::PARLEY_WIDTH * window.width / (window.height * aspect));
            let half_width = height * aspect * window.height / window.width;
            let right = self
                .layout()
                .stack_front(camera)
                .map_or(ratio::PARLEY_EDGE, |(left, _)| {
                    window.ndc(left.x, left.y).x - ratio::PARLEY_STACK_GAP
                });
            let x = pile
                .x
                .min(right - half_width)
                .max(-ratio::PARLEY_EDGE + half_width);
            let mut y = if pile.y > 0.0 {
                ratio::PARLEY_FAR_Y
            } else if self.layout().regions.len() > 2 && self.layout().pager.is_none() {
                -ratio::PARLEY_GRID_Y
            } else {
                -ratio::PARLEY_NEAR_Y
            };
            // On a two-player phone layout the middle band (and its phase icon, which is
            // centred on the band and can extend above it) sits above vertical centre; keep
            // the far reveal above both.
            if pile.y > 0.0
                && let Some(bands) = self.layout().bands
            {
                let phase_half = f32::from(kit_ui::widgets::icons::PHASE_SIDE) / 2.0;
                let phase_top = bands.middle.top + bands.middle.height / 2.0 - phase_half;
                let max_bottom = bands.middle.top.min(phase_top) - space::S;
                let half_h = height * window.height / 2.0;
                let min_centre = camera.window.safe_area.top + half_h;
                let max_centre = (max_bottom - half_h).max(min_centre);
                let min_ndc_y = 1.0 - 2.0 * max_centre / window.height;
                y = y.max(min_ndc_y);
            }
            (Vec2::new(x, y), height)
        };
        camera.screen_pose(at, self.data().revealed.depth, Quat::IDENTITY, height)
    }

    /// Keeps `object`, the record of a card held up to be read, for the Revealed Cards pile to
    /// draw its face from once the step that holds it up plays.
    pub fn reveal(&mut self, object: &ObjectView) {
        let slot = usize::from(object.slot.0);
        if self.revealed.len() <= slot {
            self.revealed.resize(slot + 1, None);
        }
        self.revealed[slot] = Some(object.clone());
    }

    /// The record of the face the card in `slot` last showed when it was held up to be read.
    pub fn revealed(&self, slot: ObjectId) -> Option<&ObjectView> {
        self.revealed.get(usize::from(slot.0))?.as_ref()
    }

    /// A public top card stays on the library. Its larger, upright face lies toward the
    /// middle of the table, clear of the neighboring graveyard along the window edge.
    pub(super) fn write_public_top(
        &self,
        shown: &ObjectView,
        pile: Pose,
        (face, back): (Option<u16>, u16),
        builder: &mut FrameBuilder,
    ) {
        let camera = self.camera();
        let window = camera.window.size;
        let card = camera.data.card;
        let tuning = self.data().revealed;
        let corners = camera.card_corners(pile.transform());
        let top = corners.iter().map(|p| p.y).fold(window.height, f32::min);
        let bottom = corners.iter().map(|p| p.y).fold(0.0, f32::max);
        let gap = tuning.step * window.height.min(window.width);
        // A fixed share of the screen covers the first lands on a narrow table.
        let centre = camera.to_screen(pile.position);
        let aspect = card.width / card.height;
        let mut width = (bottom - top) * kit_base::tokens::ratio::PUBLIC_TOP_SCALE * aspect;
        // On the right the pile is foreshortened by the table camera. Keep the
        // upright card at least as wide and clear of the controls at the edge.
        let on_right = centre.x > window.width / 2.0;
        if on_right {
            let left = corners.iter().map(|p| p.x).fold(window.width, f32::min);
            let right = corners.iter().map(|p| p.x).fold(0.0, f32::max);
            width = width.max(right - left);
        }
        let width = width.min(window.width - 2.0 * gap);
        let height = width / aspect;
        let margin = (width / 2.0 + gap / 2.0).min(window.width / 2.0);
        let x = if on_right {
            centre.x.min(window.width - margin)
        } else {
            margin
        };
        let y = if centre.y < window.height / 2.0 {
            bottom + gap + height / 2.0
        } else {
            top - gap - height / 2.0
        };
        let at = Vec2::new(2.0 * x / window.width - 1.0, 1.0 - 2.0 * y / window.height);
        let pose = camera.screen_pose(at, tuning.depth, Quat::IDENTITY, height / window.height);
        let look = Look::new(pose, face, None, StateBits::PASSES, false);
        let id = ElementId(REVEALED_FACE + u32::from(shown.slot.0));
        let name = shown.printed_name().unwrap_or("");
        self.write_look(
            name,
            (id, Role::Card, 1),
            Place::Revealed,
            &look,
            back,
            builder,
        );
    }

    /// Writes the visible faces of the Revealed Cards pile at `now`, each growing into its
    /// place over the interval that held it up.
    /// Faces come from `faces`, and backs from layer `back`.
    pub(super) fn write_revealed(
        &self,
        faces: &Faces,
        (back, now): (u16, u64),
        revealed: impl Iterator<Item = (ObjectId, Interval)> + Clone,
        builder: &mut FrameBuilder,
    ) {
        let count = revealed.clone().count();
        if count == 0 {
            return;
        }
        // Later faces lie nearer the eye so they cover the ones underneath. The x and y
        // offsets are in normalized device coordinates, and depth is in millimetres.
        let tuning = self.data().revealed;
        let pile = Pile {
            step: Vec3::new(tuning.step, 0.0, -1.0),
        }
        .limited(count, tuning.reach);
        let (at, height) = self.layout().revealed.unwrap_or((tuning.at, tuning.height));
        for (index, (slot, begins)) in revealed.enumerate() {
            let Some(shown) = self.revealed(slot) else {
                continue;
            };
            let offset = pile.offset(index);
            let rest = self.camera().screen_pose(
                at + offset.truncate(),
                tuning.depth + offset.z,
                Quat::IDENTITY,
                height,
            );
            let growing = Segment {
                shape: Shape::Grown(self.data().verbs.showcase),
                ..Segment::between(rest, rest, begins, Curve::LINEAR)
            };
            let look = Look {
                pose: growing.pose_at(now),
                tint: [255, 255, 255],
                dissolve: 0.0,
                whiten: 0.0,
                face: face_of(faces, shown),
                full: None,
                // A press goes through a face to the permanent under it, as the web's
                // Revealed Cards lie over rows on purpose (`DESKTOP_REVEALED`); the pill and
                // the viewer are how a face is opened.
                state: StateBits::PASSES,
                interactive: false,
            };
            let place = Place::Revealed;
            let id = ElementId(REVEALED_FACE + u32::from(slot.0));
            let name = shown.printed_name().unwrap_or("");
            self.write_look(name, (id, Role::Card, 1), place, &look, back, builder);
        }
    }
}
