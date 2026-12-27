//! Which limits on the spells a player casts each turn the engine counts.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Filter, Players};

use super::{RuleKind, Unchecked};

/// The kind of "[players] can't cast more than so many [spells] each turn". The layers find the
/// player an Aura enchants, for "Enchanted player can't cast ...".
pub(super) fn of_spell_cap(players: Players, spells: Filter) -> Result<RuleKind, Unchecked> {
    let counted = matches!(
        spells,
        Filter::Any
            | Filter::Not(Filter::Types(_) | Filter::SubtypeWord(_))
            | Filter::SubtypeWord(_)
    );
    if !counted {
        return Err(Unchecked::Filter);
    }
    if matches!(
        players,
        Players::You | Players::EachOpponent | Players::EachPlayer | Players::Enchanted
    ) {
        Ok(RuleKind::SpellCap)
    } else {
        Err(Unchecked::Players)
    }
}
