//! What an instruction calls the object its trigger was about, where Oracle text says "it".

use super::super::Ctx;
use crate::effect::Objects;
use crate::trigger::{DealtTo, Trigger, TriggerEvent};

impl Ctx {
    /// The object a permanent is attached to: "it" for the creature that entered, as in
    /// "whenever a creature you control enters, you may attach this Equipment to it".
    pub(in crate::render) fn attach_host(&mut self, to: Objects) -> String {
        let entered = |trigger: &Trigger| trigger.event == TriggerEvent::Enters;
        if to == Objects::TriggeredOn && self.trigger.is_some_and(entered) {
            "it".to_owned()
        } else {
            self.objects(to)
        }
    }

    /// The object a token copies: "it" for the source of a player's damage, as in "whenever a
    /// creature you control deals combat damage to a player, create a token that's a copy of
    /// it". A creature that entered is "that creature".
    pub(in crate::render) fn copied_object(&mut self, of: Objects) -> String {
        let dealt = |trigger: &Trigger| {
            matches!(
                trigger.event,
                TriggerEvent::DealsDamage {
                    to: DealtTo::Player | DealtTo::PlayerOrPlaneswalker,
                    ..
                }
            )
        };
        if of == Objects::TriggeredOn && self.trigger.is_some_and(dealt) {
            "it".to_owned()
        } else {
            self.objects(of)
        }
    }
}
