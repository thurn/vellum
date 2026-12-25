// Generated from the card store by `just card header`: notes go below the end marker.
//! Kokusho, the Evening Star {4}{B}{B}
//! Legendary Creature — Dragon Spirit, 5/5
//!
//! Flying
//! When Kokusho dies, each opponent loses 5 life. You gain life equal to the life lost this way.
// End of the generated card header.
// Provisional (unread 5d1b9d0b6e1a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KokushoTheEveningStar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[
            lose_life(each_opponent(), 5),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();
