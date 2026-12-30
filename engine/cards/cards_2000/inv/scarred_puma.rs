// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarred Puma {R}
//! Creature — Cat, 2/1
//!
//! This creature can't attack unless a black or green creature also attacks.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarredPuma
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UnlessAlso {
            attack: true,
            block: false,
            creatures: Objects::This,
            with: Filter::All(&[
                Filter::Colors(Colors::BLACK.union(Colors::GREEN)),
                creature(),
            ]),
        },
        when: When::AsUsual,
    })])
    .card();
