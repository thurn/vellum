//! Load checks for haunt ([`crate::KeywordEffect::Haunt`],
//! [`crate::TriggerEvent::HauntedCreatureDies`],
//! [`crate::TriggerEvent::PutIntoGraveyardByResolving`]).

use super::{Checked, Malformed};
use crate::ability::{Ability, Behavior};
use crate::characteristics::Types;
use crate::definition::Face;
use crate::effect::{Effect, KeywordEffect};
use crate::filter::Filter;
use crate::ids::ZoneSet;
use crate::target::TargetKind;
use crate::trigger::{Subject, Trigger, TriggerEvent};

/// Whether `ability` is structurally [`Ability::haunt`] or [`Ability::haunt_spell`].
const fn is_haunt_ability(ability: &Ability) -> bool {
    let Some(trigger) = ability.trigger() else {
        return false;
    };
    if trigger.alternative.is_some()
        || trigger.delayed
        || trigger.until.is_some()
        || !matches!(trigger.subject, Subject::This)
        || ability.condition().is_some()
    {
        return false;
    }
    let [target] = ability.targets() else {
        return false;
    };
    if !matches!(
        (target.kind, target.filter),
        (TargetKind::Permanent, Filter::Types(Types::CREATURE))
    ) {
        return false;
    }
    if !matches!(
        ability.body(),
        Behavior::Data(Effect::Keyword(KeywordEffect::Haunt))
    ) {
        return false;
    }
    let zones = ability.zones();
    (matches!(trigger.event, TriggerEvent::Dies)
        && zones.includes(ZoneSet::BATTLEFIELD)
        && ZoneSet::BATTLEFIELD.includes(zones))
        || (matches!(trigger.event, TriggerEvent::PutIntoGraveyardByResolving)
            && zones.includes(ZoneSet::GRAVEYARD)
            && ZoneSet::GRAVEYARD.includes(zones))
}

/// [`KeywordEffect::Haunt`] may appear only as the body of [`Ability::haunt`] or
/// [`Ability::haunt_spell`].
pub(super) const fn effect_in(ability: &Ability) -> Checked {
    if is_haunt_ability(ability) {
        Ok(())
    } else {
        Err(Malformed::Haunt)
    }
}

const fn trigger_has(trigger: &Trigger, event: TriggerEvent) -> bool {
    let mut current = Some(trigger);
    while let Some(t) = current {
        if matches!(
            (t.event, event),
            (
                TriggerEvent::HauntedCreatureDies,
                TriggerEvent::HauntedCreatureDies
            ) | (
                TriggerEvent::PutIntoGraveyardByResolving,
                TriggerEvent::PutIntoGraveyardByResolving
            )
        ) {
            return true;
        }
        current = t.alternative;
    }
    false
}

const fn face_has_haunt(face: &Face) -> bool {
    let mut i = 0;
    while i < face.abilities.len() {
        if is_haunt_ability(&face.abilities[i]) {
            return true;
        }
        i += 1;
    }
    false
}

/// Checks that [`TriggerEvent::HauntedCreatureDies`] appears only on a face that has a haunt
/// ability, and [`TriggerEvent::PutIntoGraveyardByResolving`] only in [`Ability::haunt_spell`].
pub(super) const fn check_trigger(face: &Face, ability: &Ability) -> Checked {
    let Some(trigger) = ability.trigger() else {
        return Ok(());
    };
    if trigger_has(trigger, TriggerEvent::PutIntoGraveyardByResolving) && !is_haunt_ability(ability)
    {
        return Err(Malformed::Haunt);
    }
    if trigger_has(trigger, TriggerEvent::HauntedCreatureDies) && !face_has_haunt(face) {
        return Err(Malformed::Haunt);
    }
    Ok(())
}
