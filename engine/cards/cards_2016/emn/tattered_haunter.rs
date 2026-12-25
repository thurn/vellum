// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattered Haunter {1}{U}
//! Creature — Spirit, 2/1
//!
//! Flying
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread ac949a410c05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TatteredHaunter
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();
