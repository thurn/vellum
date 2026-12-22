// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulamog's Crusher {8}
//! Creature — Eldrazi, 8/8
//!
//! Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of
//! their choice.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft b8dbff080d1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlamogsCrusher
    .abilities(&[
        Ability::annihilator(2),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
