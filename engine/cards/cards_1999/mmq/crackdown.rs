// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackdown {2}{W}
//! Enchantment
//!
//! Nonwhite creatures with power 3 or greater don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread dfc9cb0357b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crackdown
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapInUntapStep(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::WHITE)),
            power_at_least(3),
        ]))),
        when: When::Never,
    })])
    .card();
