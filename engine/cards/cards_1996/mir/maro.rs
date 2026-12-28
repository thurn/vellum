// Generated from the card store by `just card header`: notes go below the end marker.
//! Maro {2}{G}{G}
//! Creature — Elemental, */*
//!
//! Maro's power and toughness are each equal to the number of cards in your hand.
// End of the generated card header.
// Provisional (unread f70abf327fa8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Maro
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&hand_of(&Players::You)),
            &Amount::Count(&hand_of(&Players::You)),
        )],
    })])
    .card();
