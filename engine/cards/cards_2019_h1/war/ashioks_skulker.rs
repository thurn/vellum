// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok's Skulker {4}{U}
//! Creature — Nightmare, 3/5
//!
//! {3}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Phase draft f30d2d6cee22: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshioksSkulker
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
