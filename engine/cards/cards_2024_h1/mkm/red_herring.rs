// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Herring {1}{R}
//! Artifact Creature — Clue Fish, 2/2
//!
//! Haste
//! This creature attacks each combat if able.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Phase draft 58186defee01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedHerring
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
