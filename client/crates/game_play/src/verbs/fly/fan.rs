//! Waypoints for flights to a hand or to the end of its row.

use glam::{Quat, Vec2, Vec3};
use kit_base::data::verbs::ApexNode;
use kit_base::pose::Pose;
use std::f32::consts::PI;

use super::StepIn;

/// Where a discarded card pauses on its way to the hand row when its owner
/// can cast it from the graveyard. The waypoint in the timing file is the
/// viewer's, whose hand is at the foot of the window. A hand at its top mirrors it, and its
/// cards lie the other way up, so the card is held that way up too rather than spinning round
/// on its way there and back.
pub(super) fn node(step: &StepIn<'_>, (from, to): (Pose, Pose)) -> ApexNode {
    let camera = step.places.camera();
    let mut node = step.verbs.fly.paths.discard_to_fan.node;
    if camera.project(from.position).y > 0.0 {
        node.ndc.y = -node.ndc.y;
    }
    if (to.rotation * Vec3::Y).dot(camera.axes()[1]) < 0.0 {
        node.rotation *= Quat::from_rotation_z(PI);
    }
    node
}

/// The card back drops beside the library before sweeping into the hand
/// (`AhTcvQ-lQQQ` 19:09.2–19:09.5). On a phone the library is at the far left.
/// Mirroring the desktop path alone took the card across the creatures and their
/// counts. Fit the drop between the top of the strip and the creatures' row.
pub(super) fn opponent_draw(step: &StepIn<'_>, from: Pose, to: Pose) -> [Vec2; 2] {
    let camera = step.places.camera();
    let start = camera.project(from.position);
    let end = camera.project(to.position);
    let mut points = step.verbs.fly.draw.opponent.nodes.map(|node| node.ndc);
    if start.x < end.x - 0.05 {
        for point in &mut points {
            point.x = -point.x;
        }
    }
    if let Some(bands) = step.places.layout().bands
        && step.table.shared.is_none()
    {
        points[0].x = start.x;
        let top = bands.opponent_strip.top;
        let height = bands.opponent_creatures.top - top;
        for point in &mut points {
            let y = top + (1.0 - point.y) * height;
            point.y = camera.window.size.ndc(0.0, y).y;
        }
    }
    points
}
