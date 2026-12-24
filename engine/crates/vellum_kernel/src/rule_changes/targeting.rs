//! Which rule changes about being a target are checked: hexproof that stops nothing and ward that
//! doesn't trigger.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Governed, Objects, When, Zone};

use super::{RuleKind, Unchecked, of_a_permanent};

/// The kind of `what`, a change to the hexproof or the ward abilities of permanents: "Creatures
/// your opponents control can be the targets of spells and abilities as though they didn't have
/// hexproof." and "Ward abilities of those creatures don't trigger." Each is of the permanents a
/// filter accepts on the battlefield, read for the controller of the one that says it.
pub(super) fn of_targeting(what: Governed, when: When) -> Result<RuleKind, Unchecked> {
    let (kind, filter) = if let (
        Governed::IgnoreHexproof(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }),
        When::AsUsual,
    ) = (what, when)
    {
        (RuleKind::IgnoresHexproof, filter)
    } else if let (
        Governed::TriggerWard(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }),
        When::Never,
    ) = (what, when)
    {
        (RuleKind::WardNeverTriggers, filter)
    } else {
        return Err(Unchecked::Rule);
    };
    if of_a_permanent(filter) {
        Ok(kind)
    } else {
        Err(Unchecked::Filter)
    }
}
