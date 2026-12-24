// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortipede {3}{B}
//! Creature — Insect, 4/1
//!
//! {2}{G}: All creatures able to block this creature this turn do so.
// End of the generated card header.
// Provisional (unread 6df3e4ec36ca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mortipede
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustBlock(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
