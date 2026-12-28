// Generated from the card store by `just card header`: notes go below the end marker.
//! Kurn, Son of Mogh {2}{B}
//! Legendary Creature — Klingon Warrior Officer, 2/3
//!
//! Deathtouch
//! Battlefront — Whenever Kurn attacks, you draw X cards and lose X life, where X is the number of
//! opponents you attacked this turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X: Amount = Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn);

pub static CARD: CardDef = Printed::KurnSonOfMogh
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[whenever_attacks(&sequence(&[
        Effect::Draw {
            player: you(),
            count: X,
        },
        Effect::LoseLife {
            player: you(),
            amount: X,
        },
    ]))
    .where_x()])
    .wordings(&[Wording::of(0).says_you_at(&[0]).joined(&[Join::And])])
    .card();
