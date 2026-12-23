// Generated from the card store by `just card header`: notes go below the end marker.
//! Emberwilde Caliph {2}{U}{R}
//! Creature — Djinn, 4/4
//!
//! Flying, trample
//! This creature attacks each combat if able.
//! Whenever this creature deals damage, you lose that much life.
// End of the generated card header.
// Phase draft e64c5d9a7351: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberwildeCaliph
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::LoseLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
