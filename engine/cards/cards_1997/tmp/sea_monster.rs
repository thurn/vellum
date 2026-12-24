// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Monster {4}{U}{U}
//! Creature — Serpent, 6/6
//!
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread c60d19f03e4b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaMonster
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
        },
        when: When::Never,
    })])
    .card();
