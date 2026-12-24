// Generated from the card store by `just card header`: notes go below the end marker.
//! Blockade Runner {3}{U}
//! Creature — Merfolk, 2/2
//!
//! {U}: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread d6f193376729, rulings, ui): `just set debt` says what is left to settle.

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
