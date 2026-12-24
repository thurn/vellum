// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Ghoul {B}
//! Creature — Zombie, 1/2
//!
//! This creature can't block Humans.
// End of the generated card header.
// Provisional (unread 18d5e4e819e4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntedGhoul
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Not(&Filter::Subtype(Subtype::Human)),
        },
        when: When::AsUsual,
    })])
    .card();
