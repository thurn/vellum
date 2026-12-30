//! What a trigger's own words make the first instruction of its effect refer back to: "it", for
//! the object the trigger names.

use crate::effect::{Amount, Effect, Objects, Players, PutOnto};
use crate::ids::Zone;
use crate::render::Ctx;
use crate::trigger::{Dealing, DealtTo, ManaEvent, Subject, Trigger, TriggerEvent};

/// Whether the ability destroys an Aura's creature for being dealt damage: "When enchanted
/// creature is dealt damage, destroy it."
pub(in crate::render) fn destroys_damaged_host(trigger: &Trigger, body: &crate::Behavior) -> bool {
    matches!(
        (trigger.event, trigger.subject),
        (
            TriggerEvent::IsDealtDamage { .. } | TriggerEvent::IsDealtDamageAtLeast(_),
            Subject::AttachedTo
        )
    ) && matches!(
        body,
        crate::Behavior::Data(Effect::Destroy {
            objects: Objects::TriggeredOn | Objects::AttachedTo,
            ..
        })
    )
}

/// Whether the trigger supplies the antecedent of "it" in its first instruction.
pub(in crate::render) fn names_itself_again(
    trigger: &Trigger,
    ability: &crate::Ability,
    effect: &Effect,
) -> bool {
    // An intervening "if" can introduce another object before the instruction.
    if !matches!(trigger.subject, Subject::This) || ability.condition().is_some() {
        return false;
    }
    let instruction = if let Effect::May {
        player: Players::You,
        effect: instruction,
    } = effect
    {
        *instruction
    } else {
        effect
    };
    matches!(
        (trigger.event, instruction),
        // The Equipment is still the only permanent named when the instruction says "attach it".
        (
            TriggerEvent::Enters,
            Effect::Attach {
                objects: Objects::This,
                to: Objects::Target(_),
            }
            | Effect::Unless {
                effect: Effect::Sacrifice(Objects::This),
                ..
            },
        )
        | (
            TriggerEvent::Dies
            | TriggerEvent::PutIntoGraveyard {
                from: Some(Zone::Battlefield),
            },
            Effect::ReturnToHand(Objects::This)
            | Effect::ReturnToBattlefield(Objects::This)
            | Effect::PutOntoBattlefield(PutOnto { objects: Objects::This, .. })
            | Effect::ReturnTransformed { cards: Objects::This, .. }
            | Effect::Keyword(vellum_card::KeywordEffect::ReturnConverted(Objects::This))
            | Effect::PutIntoLibrary { objects: Objects::This, .. }
            | Effect::Exile(Objects::This),
        )
        // A player is referred to as "that player". A damaged permanent could itself be "it".
        | (
            TriggerEvent::DealsDamage {
                dealing: Dealing::Combat,
                to: DealtTo::Anything | DealtTo::Player,
                ..
            },
            Effect::DealDamage { .. },
        )
        | (
            TriggerEvent::DealsDamage {
                to: DealtTo::Anything | DealtTo::Player,
                ..
            }
            | TriggerEvent::Attacks
            | TriggerEvent::Enters
            | TriggerEvent::Mana(ManaEvent::AbilityResolves),
            Effect::AddCounters {
                objects: Objects::This,
                count: Amount::Fixed(_) | Amount::Carried | Amount::ThatMany | Amount::X,
                ..
            },
        )
        | (
            TriggerEvent::Attacks | TriggerEvent::AttacksBattle,
            Effect::Modify {
                objects: Objects::This,
                ..
            },
        )
    )
}

impl Ctx {
    /// Render just the first instruction with the trigger's antecedent. Later instructions
    /// can follow a phrase that introduced a different object.
    pub(in crate::render) fn first_trigger_instruction(
        &mut self,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        let (Some(trigger), Some(ability)) = (self.trigger, self.ability) else {
            return None;
        };
        let crate::Behavior::Data(Effect::Sequence([first, ..])) = ability.body() else {
            return None;
        };
        if !std::ptr::eq(first, effect) || !names_itself_again(trigger, &ability, effect) {
            return None;
        }
        Some(self.effect_on_it(effect))
    }
}
