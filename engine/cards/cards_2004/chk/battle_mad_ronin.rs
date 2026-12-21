// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle-Mad Ronin {1}{R}
//! Creature — Human Samurai, 1/1
//!
//! Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft ef0359f08093: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleMadRonin
    .abilities(&[
        Ability::bushido(2),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
