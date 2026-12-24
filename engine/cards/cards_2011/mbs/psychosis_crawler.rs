// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychosis Crawler {5}
//! Artifact Creature — Phyrexian Horror, */*
//!
//! Psychosis Crawler's power and toughness are each equal to the number of cards in your hand.
//! Whenever you draw a card, each opponent loses 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychosisCrawler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
            )],
        }),
        Ability::triggered(&const { Trigger::draws(Players::You) })
            .effect(&lose_life(each_opponent(), 1)),
    ])
    .card();
