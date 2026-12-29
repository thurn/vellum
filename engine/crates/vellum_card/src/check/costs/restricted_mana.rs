//! Whether the engine can remember the restriction and the rider of mana with the mana.

use super::super::{Checked, Malformed, Scope, is_reflexive};
use crate::filter::Filter;
use crate::{AlsoPays, ManaRestriction, Modification, Rider};

/// Whether the restriction on the mana an instruction adds is one the engine remembers with
/// it: with no value its source chose, which a source that has left no longer has, and with no
/// rider but one that gives a spell keywords or abilities of the face ([`Rider::Gains`]) or has a
/// reflexive ability of the face trigger ([`Rider::Triggers`], [`Rider::TriggersThisTurn`]). The
/// rules number the others only for a mana ability. A granted ability gives none of the face's
/// abilities, as its mana remembers the card that has the ability and not the one that grants it.
pub(in crate::check) const fn restricted_mana(scope: Scope<'_>, effect: &crate::Effect) -> Checked {
    let Some(restriction) = effect.restricted_mana() else {
        return Ok(());
    };
    if restriction.cast.chosen_values() > 0 {
        return Err(Malformed::NotYet(
            "a chosen value in the restriction of mana an instruction adds",
        ));
    }
    if let Err(malformed) = rides_this_turn(restriction) {
        return Err(malformed);
    }
    let (spells, modifications) = match restriction.rider {
        None => return Ok(()),
        Some(Rider::Gains {
            spells,
            modifications,
            ..
        }) => (spells, modifications),
        Some(Rider::Triggers { spells, ability } | Rider::TriggersThisTurn { spells, ability }) => {
            if scope.granted || !is_reflexive(scope.face.abilities, ability) {
                return Err(Malformed::Delayed);
            }
            (spells, [].as_slice())
        }
        Some(
            Rider::Rule(_)
            | Rider::RuleFor { .. }
            | Rider::WheneverCast { .. }
            | Rider::CopyPaidAction { .. }
            | Rider::OfferExileOnResolution { .. }
            | Rider::EntersWithCounters { .. }
            | Rider::EntersWithCountersBy { .. },
        ) => {
            return Err(Malformed::NotYet(
                "a rider other than what a spell gains or what triggers, on mana an instruction adds",
            ));
        }
    };
    if spells.chosen_values() > 0 {
        return Err(Malformed::NotYet(
            "a chosen value in the rider of mana an instruction adds",
        ));
    }
    let mut i = 0;
    while i < modifications.len() {
        if !matches!(modifications[i], Modification::AddKeywords(_))
            && (scope.granted || !matches!(modifications[i], Modification::Grant(_)))
        {
            return Err(Malformed::NotYet(
                "mana an instruction adds that gives a spell other than keywords or the face's abilities",
            ));
        }
        if let Err(malformed) = scope.modification(&modifications[i]) {
            return Err(malformed);
        }
        i += 1;
    }
    Ok(())
}

/// Whether mana whose rider lasts only for the turn ([`Rider::TriggersThisTurn`]) pays for
/// anything, as the engine makes it plain mana once the turn is over.
pub(in crate::check) const fn rides_this_turn(restriction: &ManaRestriction) -> Checked {
    if matches!(restriction.rider, Some(Rider::TriggersThisTurn { .. }))
        && !(matches!(restriction.also, AlsoPays::Everything)
            && matches!(restriction.cast, Filter::Any)
            && restriction.from.holds_all())
    {
        return Err(Malformed::NotYet(
            "a rider for the turn on mana that pays for only some things",
        ));
    }
    Ok(())
}
