// Generated from the card store by `just card header`: notes go below the end marker.
//! Hinterland Drake {2}{U}
//! Creature — Drake, 2/3
//!
//! Flying
//! This creature can't block artifact creatures.
// End of the generated card header.
// Provisional (unread 07f095b72c43, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HinterlandDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Not(&Filter::Types(Types::ARTIFACT)),
        },
        when: When::AsUsual,
    })])
    .card();
