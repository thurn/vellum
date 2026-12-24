// Generated from the card store by `just card header`: notes go below the end marker.
//! Gibbering Hyenas {2}{G}
//! Creature — Hyena, 3/2
//!
//! This creature can't block black creatures.
// End of the generated card header.
// Provisional (unread c02e30adbd6d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GibberingHyenas
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Not(&Filter::Colors(Colors::BLACK)),
        },
        when: When::AsUsual,
    })])
    .card();
