//! The recipients among whom a player divides damage or counters.

use vellum_engine::layout::Queue;
use vellum_engine::state::{CastStep, Pending};
use vellum_engine::{Layout, Observation};

use super::super::{ObjectId, side};
use crate::script::Subject;

/// A division's remaining recipients in announcement order. The decision's object set alone
/// loses that order and cannot name players.
pub fn division_targets<L: Layout>(obs: Observation<'_, L>) -> Option<Vec<Subject>> {
    let Pending::Casting(casting) = obs.shown().pending() else {
        return None;
    };
    let CastStep::Divide { place, .. } = casting.step else {
        return None;
    };
    let entry = obs.stack().last()?;
    let targets = entry.targets.as_slice().get(place.index()..)?;
    let spec = targets.first()?.spec();
    Some(
        targets
            .iter()
            .take_while(|target| target.spec() == spec)
            .filter_map(|target| {
                if let Some(object) = target.as_object() {
                    Some(Subject::Object {
                        slot: ObjectId::of(object.slot),
                    })
                } else {
                    target.as_player().map(|player| Subject::Player {
                        player: side(obs, player),
                    })
                }
            })
            .collect(),
    )
}
