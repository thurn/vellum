// Generated from the card store by `just card header`: notes go below the end marker.
//! Frilled Sea Serpent {4}{U}{U}
//! Creature — Serpent, 4/6
//!
//! {5}{U}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 24f18560cb90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrilledSeaSerpent
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{U}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
