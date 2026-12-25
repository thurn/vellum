// Generated from the card store by `just card header`: notes go below the end marker.
//! Scholar of Athreos {2}{W}
//! Creature — Human Cleric, 1/4
//!
//! {2}{B}: Each opponent loses 1 life. You gain life equal to the life lost this way.
// End of the generated card header.
// Provisional (unread aa3909173fb3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScholarOfAthreos
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
