//! "The first creature" and "the other creature": the creature of a trigger on what this is
//! attached to, named once the ability also names a second creature.

use super::Ctx;
use crate::effect::Objects;
use crate::{DealtTo, Subject, TriggerEvent};

impl Ctx {
    /// "The other creature": the creature the attached one dealt damage to (Charisma).
    pub(super) fn other_of_the_attached(&self, objects: Objects) -> Option<&'static str> {
        let trigger = self.trigger?;
        let damaged = matches!(
            trigger.event,
            TriggerEvent::DealsDamage {
                to: DealtTo::Permanent(_),
                ..
            }
        );
        (objects == Objects::TriggeredOn
            && damaged
            && matches!(trigger.subject, Subject::AttachedTo))
        .then_some("the other creature")
    }

    /// "The first creature": the attached creature the trigger named, once the ability also
    /// targets a creature (Laccolith Rig).
    pub(super) fn first_beside_a_target(&self, objects: Objects) -> Option<&'static str> {
        let trigger = self.trigger?;
        (objects == Objects::TriggeredOn
            && matches!(trigger.subject, Subject::AttachedTo)
            && !self.targets.is_empty())
        .then_some(match trigger.event {
            // "If that player does, the attacking creature assigns no combat damage".
            TriggerEvent::AttacksAndIsntBlocked => "the attacking creature",
            _ => "the first creature",
        })
    }
}
