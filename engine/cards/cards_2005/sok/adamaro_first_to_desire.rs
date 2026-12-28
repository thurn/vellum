// Generated from the card store by `just card header`: notes go below the end marker.
//! Adamaro, First to Desire {1}{R}{R}
//! Legendary Creature — Spirit, */*
//!
//! Adamaro's power and toughness are each equal to the number of cards in the hand of the opponent
//! with the most cards in hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of cards in the hand of the opponent with the most cards in hand".
const MOST: Amount = Amount::Most(
    Players::EachOpponent,
    &Amount::Count(&hand_of(&Players::You)),
);

pub static CARD: CardDef = Printed::AdamaroFirstToDesire
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[pt_are(&MOST, &MOST)],
    })])
    .card();
