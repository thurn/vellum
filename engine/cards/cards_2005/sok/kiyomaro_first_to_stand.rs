// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiyomaro, First to Stand {3}{W}{W}
//! Legendary Creature — Spirit, */*
//!
//! Kiyomaro's power and toughness are each equal to the number of cards in your hand.
//! As long as you have four or more cards in hand, Kiyomaro has vigilance.
//! Whenever Kiyomaro deals damage, if you have seven or more cards in hand, you gain 7 life.
// End of the generated card header.
// Provisional (unread 6ba3093274d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiyomaroFirstToStand
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&Trigger::DEALS_DAMAGE)
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&gain_life(you(), 7)),
    ])
    .card();
