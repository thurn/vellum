//! The kind of a change that gives spells a way to pay for them.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::Governed;

use super::{RuleKind, Unchecked, of_a_spells_characteristics, of_cast_zone_and_characteristics};

/// The kind of `what`, a static ability's grant of convoke or another way of paying.
pub(super) fn of_payment(what: Governed) -> Result<RuleKind, Unchecked> {
    let Governed::GrantPayment { spells, .. } = what else {
        return Err(Unchecked::Rule);
    };
    // "Noncreature spells you cast from exile have convoke": the zone is read of the spell as
    // its cost is paid, as a cost change's is.
    if !of_a_spells_characteristics(spells) && !of_cast_zone_and_characteristics(spells) {
        return Err(Unchecked::Filter);
    }
    Ok(RuleKind::GrantPayment)
}
