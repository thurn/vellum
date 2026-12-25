// Generated from the card store by `just card header`: notes go below the end marker.
//! Soramaro, First to Dream {4}{U}{U}
//! Legendary Creature — Spirit, */*
//!
//! Flying
//! Soramaro's power and toughness are each equal to the number of cards in your hand.
//! {4}, Return a land you control to its owner's hand: Draw a card.
// End of the generated card header.
// Provisional (unread 31a565cc5321, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoramaroFirstToDream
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
        Ability::activated(Cost::of(
            mana("{4}"),
            &[CostPart::return_to_hand(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))],
        ))
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
