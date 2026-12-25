// Generated from the card store by `just card header`: notes go below the end marker.
//! Whimwader {4}{U}
//! Creature — Elemental, 6/4
//!
//! This creature can't attack unless defending player controls a blue permanent.
// End of the generated card header.
// Provisional (unread 027b55b099a0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whimwader
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: Some(Filter::Colors(Colors::BLUE)),
        },
        when: When::Never,
    })])
    .card();
