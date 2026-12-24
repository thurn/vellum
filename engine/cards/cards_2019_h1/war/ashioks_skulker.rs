// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok's Skulker {4}{U}
//! Creature — Nightmare, 3/5
//!
//! {3}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread f30d2d6cee22, rulings, ui): `just set debt` says what is left to settle.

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
