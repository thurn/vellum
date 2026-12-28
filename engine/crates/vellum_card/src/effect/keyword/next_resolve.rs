//! "The next time you cast an instant or sorcery spell from your hand this turn, put that card into
//! your hand instead of into your graveyard as it resolves" ([`KeywordEffect::NextResolveToHand`]),
//! and "the next instant or sorcery spell you cast this turn can't be countered"
//! ([`KeywordEffect::NextSpellOfKindCantBeCountered`]), which wait for a cast in the same way.

use super::KeywordEffect;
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

/// What an effect waits for, and what becomes of the spell when it is cast.
#[derive(Clone, Copy, Debug)]
pub struct WaitsForCast {
    pub spells: &'static Filter,
    /// The zone it must be cast from, or any at all.
    pub from: Option<Zone>,
    /// "It can't be countered", where the spell otherwise goes to a hand as it resolves.
    pub cant_be_countered: bool,
}

impl Ability {
    /// The place of the instruction that waits for a cast, `target` (by pointer identity) among
    /// the instructions of this ability that start a lasting replacement
    /// ([`Ability::lasting_replacement_part`]).
    pub fn next_resolve_part(&self, target: &KeywordEffect) -> Option<u8> {
        self.lasting_part(
            &|instruction| matches!(instruction, Effect::Keyword(k) if core::ptr::eq(*k, target)),
        )
    }

    /// What the instruction at `part` ([`Ability::next_resolve_part`]) waits for, or none if another
    /// lasting replacement is there.
    pub fn next_resolve_at(&self, part: u8) -> Option<WaitsForCast> {
        let Effect::Keyword(keyword) = self.lasting_at(part)? else {
            return None;
        };
        if let KeywordEffect::NextResolveToHand { spells, from, .. } = keyword {
            Some(WaitsForCast {
                spells,
                from: Some(*from),
                cant_be_countered: false,
            })
        } else if let KeywordEffect::NextSpellOfKindCantBeCountered { spells, .. } = keyword {
            Some(WaitsForCast {
                spells,
                from: None,
                cant_be_countered: true,
            })
        } else {
            None
        }
    }
}
