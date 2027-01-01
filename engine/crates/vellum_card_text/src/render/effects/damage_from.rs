//! "[Object] deals [damage] to [recipients]", where the effect names the source.

use super::Ctx;
use crate::Recipients;
use crate::counter::CounterKind;
use crate::effect::{Amount, Objects};

impl Ctx {
    /// An [`DamageInstruction::DealDamageFrom`](crate::effect::DamageInstruction::DealDamageFrom).
    pub(super) fn damage_from(
        &mut self,
        from: Objects,
        to: &Recipients,
        amount: Amount,
    ) -> Vec<String> {
        let plural = self.is_plural(from);
        // "It deals that much damage" after a damage trigger naming the creature.
        let subject = if matches!(from, Objects::TriggeredOn | Objects::Carried)
            && self.trigger.is_some_and(|trigger| {
                matches!(
                    trigger.event,
                    crate::TriggerEvent::IsDealtDamage { .. }
                        | crate::TriggerEvent::IsDealtDamageAtLeast(_)
                )
            }) {
            self.naming(from, "it".to_owned())
        } else {
            self.objects(from)
        };
        let verb = if plural { "each deal" } else { "deals" };
        let damage = if amount == Amount::Power(from) {
            let whose = self.naming(from, if plural { "their" } else { "its" }.to_owned());
            format!("damage equal to {whose} power")
        } else if amount == Amount::Counters(from, CounterKind::Loyalty) && !plural {
            let whose = self.naming(from, "its".to_owned());
            format!("damage equal to {whose} loyalty")
        } else {
            self.quantity(amount, "damage")
        };
        if *to == crate::Recipients::Permanents(from) && amount == Amount::Power(from) && !plural {
            return vec![format!(
                "{subject} {verb} damage to itself equal to its power"
            )];
        }
        vec![format!(
            "{subject} {verb} {damage} to {}",
            self.recipients(*to)
        )]
    }
}
