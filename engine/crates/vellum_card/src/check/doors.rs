//! The doors of a Room: only a half of one has an ability that triggers on "this door".

use super::{Checked, Malformed};
use crate::definition::{CardDef, Shape};
use crate::trigger::{Subject, Trigger, TriggerEvent};

/// Each "when you unlock this door" of the card is an ability of a Room's half, about that Room
/// ([CR 709.5h]): "Some abilities trigger when a player unlocks a particular half of a
/// permanent."
///
/// [CR 709.5h]: https://yawgatog.com/resources/magic-rules/#R7095h
pub(super) const fn card(def: &CardDef) -> Checked {
    let room = matches!(def.shape, Shape::Room);
    let mut f = 0;
    while f < def.faces.len() {
        let abilities = def.faces[f].abilities;
        let mut i = 0;
        while i < abilities.len() {
            let mut trigger = abilities[i].trigger();
            while let Some(event) = trigger {
                if !well_formed(event, room) {
                    return Err(Malformed::Doors);
                }
                trigger = event.alternative;
            }
            i += 1;
        }
        f += 1;
    }
    Ok(())
}

const fn well_formed(trigger: &Trigger, room: bool) -> bool {
    !matches!(trigger.event, TriggerEvent::UnlocksDoor)
        || (room && matches!(trigger.subject, Subject::This))
}
