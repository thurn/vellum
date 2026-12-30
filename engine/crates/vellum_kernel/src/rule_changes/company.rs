//! "This creature can't attack unless a black or green creature also attacks.", and "only creatures
//! in the chosen piles can block this turn."
//!
//! Implements: none. The parent module's rules.

use vellum_card::{Filter, Governed, Objects, Players, RuleChange};

use super::combat::for_controller;
use super::{RuleKind, Unchecked, of_a_permanent};

/// The kind of [`Governed::UnlessAlso`], of the creature with the ability or of the one that the
/// permanent with it is attached to. The filter is read of each creature as attackers or blockers
/// are declared, for the player and in the words of the permanent that says it.
pub(super) fn of_unless_also(rule: &RuleChange, with: Filter) -> Result<RuleKind, Unchecked> {
    let Governed::UnlessAlso {
        attack,
        block,
        creatures: Objects::This | Objects::AttachedTo,
        ..
    } = rule.what
    else {
        return Err(Unchecked::Rule);
    };
    if !attack && !block {
        return Err(Unchecked::Rule);
    }
    if !of_a_permanent(with) || with.needs_a_resolution() || with.reads_source_power() {
        return Err(Unchecked::Filter);
    }
    for_controller(rule, RuleKind::Alone)
}

/// The kind of [`Governed::OnlyTheseAttack`] and [`Governed::OnlyTheseBlock`], for the players whose
/// creatures were separated. A resolved effect alone says it, which keeps the creatures
/// ([`super::number`]).
pub(super) fn of_piles(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    if !matches!(
        rule.players,
        Players::You | Players::ThatPlayer | Players::EachOpponent | Players::EachPlayer
    ) {
        return Err(Unchecked::Players);
    }
    if let Governed::OnlyTheseAttack(Objects::Those) = rule.what {
        Ok(RuleKind::CantAttack)
    } else if let Governed::OnlyTheseBlock(Objects::Those) = rule.what {
        Ok(RuleKind::CantBlock)
    } else {
        Err(Unchecked::Rule)
    }
}
