//! The short inward arc a milled card takes between its two piles, and the loop beside the pile of
//! a card whose two piles lie one under the other.

use glam::Vec2;
use kit_base::pose::{Pose, Shape, Spline, SplineNode};
use vellum_protocol::protocol::ZoneName;
use vellum_protocol::script::Act;

use super::{StepIn, clamped_to_safe_area};

/// How far the card moves to clear the pile, in card widths.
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

/// On a phone, exile lies under the graveyard. A straight flight between the two can
/// disappear into the pile, so take the card out beside it first. Leave separate piles alone.
pub(super) fn between_stacked_piles(step: &StepIn<'_>, from: Pose, to: Pose) -> Option<Shape> {
    use ZoneName::{Exile, Graveyard};

    let Act::Fly {
        from: origin,
        object,
        ..
    } = step.act
    else {
        return None;
    };
    if !matches!(
        (*origin, object.zone),
        (Graveyard, Exile) | (Exile, Graveyard)
    ) {
        return None;
    }
    let camera = step.places.camera();
    let start = camera.to_screen(from.position);
    let end = camera.to_screen(to.position);
    let card = size(step, &to);
    if start.distance(end) > card.x / 2.0 {
        return None;
    }
    let off = if end.y < camera.window.size.height / 2.0 {
        // Above the middle, an opponent's badge or hand stands beside the pile, so loop
        // into the table below it instead of across them.
        Vec2::Y * (card.y * ASIDE)
    } else {
        let inward = if end.x < camera.window.size.width / 2.0 {
            1.0
        } else {
            -1.0
        };
        Vec2::X * (inward * card.x * ASIDE)
    };
    Some(through(step, (from, to), off))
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
