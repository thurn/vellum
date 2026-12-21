// Generated from the card store by `just card header`: notes go below the end marker.
//! Blockade Runner {3}{U}
//! Creature — Merfolk, 2/2
//!
//! {U}: This creature can't be blocked this turn.
// End of the generated card header.
// Phase draft d6f193376729: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlockadeRunner
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
