//! The short inward arc a milled card takes between its two piles, and the loop beside the pile of
//! a card whose two piles lie one under the other.

use glam::Vec2;
use kit_base::pose::{Pose, Shape, Spline, SplineNode};
use vellum_protocol::protocol::ZoneName;
use vellum_protocol::script::Act;

use super::{StepIn, clamped_to_safe_area};

/// How far beside its pile a card of [`from_beneath`] comes, in card widths: clear of the pile.
const ASIDE: f32 = 1.1;

pub(super) fn path(step: &StepIn<'_>, from: Pose, to: Pose) -> Shape {
    let camera = step.places.camera();
    let flight = &step.verbs.fly.mill;
    let board = camera.window.size.height / 2.0;
    let start = camera.to_screen(from.position);
    let end = camera.to_screen(to.position);
    let toward_board = if start.y < board { 1.0 } else { -1.0 };
    let tall = size(step, &to).y;
    through(
        step,
        (from, to),
        start.lerp(end, flight.across) - end + Vec2::Y * (toward_board * tall * flight.rise),
    )
}

/// The path of a card that leaves exile for the graveyard its exile pile lies under, as on the
/// phone: out beside the pile, toward the middle of the window, and back on top of it. The straight
/// way has no length, and showed only the graveyard's top card changing. None where the piles lie
/// apart.
pub(super) fn from_beneath(step: &StepIn<'_>, from: Pose, to: Pose) -> Option<Shape> {
    let Act::Fly {
        from: ZoneName::Exile,
        object,
        ..
    } = step.act
    else {
        return None;
    };
    if object.zone != ZoneName::Graveyard {
        return None;
    }
    let camera = step.places.camera();
    let start = camera.to_screen(from.position);
    let end = camera.to_screen(to.position);
    let wide = size(step, &to).x;
    if start.distance(end) > wide / 2.0 {
        return None;
    }
    let inward = if end.x < camera.window.size.width / 2.0 {
        1.0
    } else {
        -1.0
    };
    Some(through(step, (from, to), Vec2::X * (inward * wide * ASIDE)))
}

/// The width and height on the window of the card at `pose`.
fn size(step: &StepIn<'_>, pose: &Pose) -> Vec2 {
    let (corners, _) = step.places.camera().card_box(pose);
    let low = corners.into_iter().fold(Vec2::INFINITY, Vec2::min);
    let high = corners.into_iter().fold(Vec2::NEG_INFINITY, Vec2::max);
    high - low
}

/// The flight between two piles by way of a point `off` from its end on the window, in points.
fn through(step: &StepIn<'_>, (from, to): (Pose, Pose), off: Vec2) -> Shape {
    let camera = step.places.camera();
    let flight = &step.verbs.fly.mill;
    let depth = camera.depth(to.position);
    let mut apex = Pose {
        position: to.position,
        rotation: from.rotation.slerp(to.rotation, 0.5),
        scale: to.scale * flight.peak,
        ..to
    };
    camera.move_in_screen(&mut apex, off);
    let apex = clamped_to_safe_area(apex, camera);
    Shape::Spline(Spline::new(
        &[SplineNode {
            position: apex.position,
            rotation: apex.rotation,
            seen_scale: apex.scale / depth,
            weight: 1.0 / flight.peak,
        }],
        1.0,
        &to,
        flight.curve(),
        (false, false),
        (camera.eye, camera.axes()[2]),
    ))
}
