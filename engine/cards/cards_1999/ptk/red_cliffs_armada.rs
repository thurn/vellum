// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Cliffs Armada {4}{U}
//! Creature — Human Soldier, 5/4
//!
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread 6b90035b62e5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedCliffsArmada
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
        },
        when: When::Never,
    })])
    .card();
