// Generated from the card store by `just card header`: notes go below the end marker.
//! Hipparion {1}{W}
//! Creature — Horse, 1/3
//!
//! This creature can't block creatures with power 3 or greater unless you pay {1}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hipparion
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockCostAgainst {
            blockers: this(),
            attackers: &power_at_least(3),
            cost: &CostPart::GenericFor(&Amount::Fixed(1)),
        },
        when: When::AsUsual,
    })])
    .card();
