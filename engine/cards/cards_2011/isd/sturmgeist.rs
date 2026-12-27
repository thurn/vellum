// Generated from the card store by `just card header`: notes go below the end marker.
//! Sturmgeist {3}{U}{U}
//! Creature — Spirit, */*
//!
//! Flying
//! Sturmgeist's power and toughness are each equal to the number of cards in your hand.
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 6c13b50a0545, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sturmgeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
            )],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
