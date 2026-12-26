// Generated from the card store by `just card header`: notes go below the end marker.
//! Marble Titan {3}{W}
//! Creature — Giant, 3/3
//!
//! Creatures with power 3 or greater don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread 5ef67e01c5b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarbleTitan
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapInUntapStep(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_least(3),
        ]))),
        when: When::Never,
    })])
    .card();
