// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Herring {1}{R}
//! Artifact Creature — Clue Fish, 2/2
//!
//! Haste
//! This creature attacks each combat if able.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread 58186defee01, rulings, ui): `just set debt` says what is left to settle.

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
