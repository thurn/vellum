// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep-Sea Serpent {4}{U}{U}
//! Creature — Serpent, 5/5
//!
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread 108ad4a695cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepSeaSerpent
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
        },
        when: When::Never,
    })])
    .card();
