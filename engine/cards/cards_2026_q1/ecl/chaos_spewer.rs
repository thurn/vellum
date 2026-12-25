// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Spewer {2}{B/R}
//! Creature — Goblin Warlock, 5/4
//!
//! When this creature enters, you may pay {2}. If you don't, blight 2. (To blight 2, put two -1/-1
//! counters on a creature you control.)
// End of the generated card header.
// Provisional (unread e8fa82c04e40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaosSpewer
    .abilities(&[when_enters(&sequence(&[
        may_pay(you(), mana("{2}")),
        if_then(
            Condition::Not(&Condition::Did),
            &Effect::Keyword(&KeywordEffect::Blight {
                player: Players::You,
                count: Amount::Fixed(2),
            }),
        ),
    ]))])
    .card();
