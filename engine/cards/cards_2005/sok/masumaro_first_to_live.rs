// Generated from the card store by `just card header`: notes go below the end marker.
//! Masumaro, First to Live {3}{G}{G}{G}
//! Legendary Creature — Spirit, */*
//!
//! Masumaro's power and toughness are each equal to twice the number of cards in your hand.
// End of the generated card header.
// Provisional (unread df88a06dddfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasumaroFirstToLive
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Times(2, &Amount::Count(&hand_of(&Players::You))),
            &Amount::Times(2, &Amount::Count(&hand_of(&Players::You))),
        )],
    })])
    .card();
