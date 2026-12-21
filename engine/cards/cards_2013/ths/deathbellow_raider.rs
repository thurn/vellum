// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbellow Raider {1}{R}
//! Creature — Minotaur Berserker, 2/3
//!
//! This creature attacks each combat if able.
//! {2}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 25261e67b55b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathbellowRaider
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&regenerate(this())),
    ])
    .card();
