//! Which limits on the spells a player casts each turn the engine counts.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Filter, Players, Types};

use super::{RuleKind, Unchecked};

/// The kind of "[players] can't cast more than [limit] [spells] each turn". The layers find the
/// player an Aura enchants, for "Enchanted player can't cast ...".
pub(super) fn of_spell_cap(
    players: Players,
    spells: Filter,
    limit: u8,
) -> Result<RuleKind, Unchecked> {
    let counted = spells == Filter::Any
        || matches!(spells, Filter::Not(&Filter::Types(types))
            if types == Types::CREATURE && limit <= 1)
        || matches!(
            spells,
            Filter::SubtypeWord(_) | Filter::Not(&Filter::SubtypeWord(_))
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
