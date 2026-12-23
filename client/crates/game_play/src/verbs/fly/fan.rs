//! The waypoint of a discarded card that flies on to the end of its owner's hand row, because
//! its owner may cast it from the graveyard.

use glam::{Quat, Vec3};
use kit_base::data::verbs::ApexNode;
use kit_base::pose::Pose;
use std::f32::consts::PI;

use super::StepIn;

/// Where the card pauses in the middle of the table. The waypoint in the timing file is the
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
