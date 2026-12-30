// Generated from the card store by `just card header`: notes go below the end marker.
//! Multani, Maro-Sorcerer {4}{G}{G}
//! Legendary Creature — Elemental Sorcerer, */*
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Multani's power and toughness are each equal to the total number of cards in all players' hands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultaniMaroSorcerer
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&hand_of(&Players::EachPlayer)),
            &Amount::Count(&hand_of(&Players::EachPlayer)),
        )],
    })])
    .card();
