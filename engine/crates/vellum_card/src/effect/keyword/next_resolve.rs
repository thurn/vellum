//! "The next time you cast an instant or sorcery spell from your hand this turn, put that card into
//! your hand instead of into your graveyard as it resolves" ([`KeywordEffect::NextResolveToHand`]).

use super::{KeywordEffect, NextSpellEffect};
use crate::effect::Effect;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{Ability, Malformed};

/// Whether the game can tell which cast the effect waits for: a zone that spells are cast from, and
/// spells told apart by what they are. The effect outlives the object that started it, so nothing
/// is left to read a chosen value, an amount or that object's targets from.
pub(super) const fn check(spells: &Filter, from: Zone) -> Result<(), Malformed> {
    if matches!(from, Zone::Battlefield | Zone::Stack) {
        return Err(Malformed::NotYet(
            "a spell cast from the battlefield or the stack",
        ));
    }
    if spells.reads_spell_targets() || spells.reads_chosen() || spells.reads_amount().is_some() {
        return Err(Malformed::NotYet(
            "a next spell told apart by more than what it is",
        ));
    }
    Ok(())
}

/// Whether the game can tell which cast a next-spell cascade grant waits for.
pub(super) const fn check_cascade(spells: &Filter) -> Result<(), Malformed> {
    if spells.reads_spell_targets() || spells.reads_chosen() || spells.reads_amount().is_some() {
        return Err(Malformed::NotYet(
            "a next spell told apart by more than what it is",
        ));
    }
    Ok(())
}

impl Ability {
    /// The place of the [`KeywordEffect::NextResolveToHand`] `target` (by pointer identity) among
    /// the instructions of this ability that start a lasting replacement
    /// ([`Ability::lasting_replacement_part`]).
    pub fn next_resolve_part(&self, target: &KeywordEffect) -> Option<u8> {
        self.lasting_part(
            &|instruction| matches!(instruction, Effect::Keyword(k) if core::ptr::eq(*k, target)),
        )
    }

    /// The spells and the zone of the [`KeywordEffect::NextResolveToHand`] at `part`
    /// ([`Ability::next_resolve_part`]), or none if another lasting replacement is there.
    pub fn next_resolve_at(&self, part: u8) -> Option<(&'static Filter, Zone)> {
        if let Effect::Keyword(KeywordEffect::NextResolveToHand { spells, from, .. }) =
            self.lasting_at(part)?
        {
            Some((spells, *from))
        } else {
            None
        }
    }

    /// The place of the [`NextSpellEffect::NextSpellCascade`] `target` (by pointer identity) among
    /// the instructions of this ability that start a lasting replacement.
    pub fn next_cascade_part(&self, target: &KeywordEffect) -> Option<u8> {
        self.lasting_part(
            &|instruction| matches!(instruction, Effect::Keyword(k) if core::ptr::eq(*k, target)),
        )
    }

    /// The spells of the [`NextSpellEffect::NextSpellCascade`] or
    /// [`NextSpellEffect::NextCascadeFor`] at `part` ([`Ability::next_cascade_part`]), or none if
    /// another lasting replacement is there.
    pub fn next_cascade_at(&self, part: u8) -> Option<&'static Filter> {
        let Effect::Keyword(keyword) = self.lasting_at(part)? else {
            return None;
        };
        if let KeywordEffect::NextSpell(NextSpellEffect::NextSpellCascade(spells)) = keyword {
            Some(spells)
        } else if let KeywordEffect::NextSpell(NextSpellEffect::NextCascadeFor(_)) = keyword {
            Some(&Filter::Any)
        } else {
            None
        }
    }
}
