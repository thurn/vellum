//! The triggered abilities that effects give cards in exile
//! ([`vellum_card::KeywordEffect::GainInExile`]). An activated one that they give is found where a
//! player looks for abilities to activate, as one given to a card in a graveyard is.
//!
//! Such an ability is printed among the grants of the card whose effect gives it, and no face of
//! the exiled card lists it. So the table's listeners don't hold it, and the trigger matcher reads
//! the grants of each exiled card that has one ([`crate::State::card_grants`]).
//!
//! Implements: none. Says which granted abilities the trigger matcher finds in exile.

use vellum_card::{Ability, AbilityKind, Behavior, CardDef, Effect, Face, KeywordEffect, ZoneSet};

use super::{Unmatched, listens_to};
use crate::event::{EventKind, Listens};

/// The kind of event that `ability` listens to as a card in exile has it, if the engine matches
/// it there: a step, a permanent entering, or the last counter of a kind leaving the card.
#[inline]
pub fn exiled_kind(ability: &Ability) -> Option<EventKind> {
    if ability.zones() != ZoneSet::EXILE {
        return None;
    }
    match listens_to(ability.trigger()?, ability.zones()) {
        Ok(Some(kind))
            if matches!(
                kind,
                EventKind::Step | EventKind::Enters | EventKind::CountersRemoved
            ) =>
        {
            Some(kind)
        }
        Ok(_) | Err(_) => None,
    }
}

/// Whether an effect of an ability of `face` gives cards in exile the face's grant at `grant`.
pub(crate) fn given_in_exile(face: &Face, grant: usize) -> bool {
    (face.abilities.iter().chain(face.grants)).any(|giver| {
        matches!(giver.body(), Behavior::Data(effect) if effect.any(&|effect| {
            matches!(effect, Effect::Keyword(KeywordEffect::GainInExile(given))
                if given.grant.index() == grant)
        }))
    })
}

/// The kinds of event that the abilities `def` gives cards in exile listen to.
///
/// # Errors
///
/// If the engine can't match one of them there.
pub(crate) fn gained(def: &CardDef) -> Result<Listens, Unmatched> {
    let mut kinds = Listens::NONE;
    for face in def.faces {
        for (i, ability) in face.grants.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated && given_in_exile(face, i) {
                let kind = exiled_kind(ability).ok_or(Unmatched::Zone)?;
                kinds |= Listens::event(kind);
            }
        }
    }
    Ok(kinds)
}
