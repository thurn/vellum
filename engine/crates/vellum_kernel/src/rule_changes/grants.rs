//! The kind of a change that gives spells or cards a way to be cast.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::Governed;

use super::{RuleKind, Unchecked, of_a_spells_characteristics, of_cast_zone_and_characteristics};

/// The kind of `what`, convoke or another way of paying, emerge or madness that its static
/// ability gives.
pub(super) fn of_grant(what: Governed) -> Result<RuleKind, Unchecked> {
    // "Noncreature spells you cast from exile have convoke": the zone is read of the spell as
    // its cost is paid, as a cost change's is.
    let (kind, read) = if let Governed::GrantPayment { spells, .. } = what {
        let read = of_a_spells_characteristics(spells) || of_cast_zone_and_characteristics(spells);
        (RuleKind::GrantPayment, read)
    } else if let Governed::GrantEmerge { spells } = what {
        (RuleKind::GrantEmerge, of_a_spells_characteristics(spells))
    } else if let Governed::GrantMadness(cards) = what {
        (RuleKind::GrantMadness, of_a_spells_characteristics(cards))
    } else {
        return Err(Unchecked::Rule);
    };
    read.then_some(kind).ok_or(Unchecked::Filter)
}
