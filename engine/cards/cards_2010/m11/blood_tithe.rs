// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Tithe {3}{B}
//! Sorcery
//!
//! Each opponent loses 3 life. You gain life equal to the life lost this way.
// End of the generated card header.
// Provisional (unread 4e0b5e5b38e4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodTithe
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[
            lose_life(each_opponent(), 3),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();
