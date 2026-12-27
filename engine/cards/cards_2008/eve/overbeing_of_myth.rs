// Generated from the card store by `just card header`: notes go below the end marker.
//! Overbeing of Myth {G/U}{G/U}{G/U}{G/U}{G/U}
//! Creature — Spirit Avatar, */*
//!
//! Overbeing of Myth's power and toughness are each equal to the number of cards in your hand.
//! At the beginning of your draw step, draw an additional card.
// End of the generated card header.
// Provisional (unread b0f23a81fd4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverbeingOfMyth
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
            )],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(&draw(you(), 1)),
    ])
    .card();
