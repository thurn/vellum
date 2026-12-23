// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant of the Vale {2}{R}
//! Creature — Human Peasant, 2/3
//!
//! {2}{R}, Discard a card: Draw a card.
//!
//! Haggle {R}
//! Instant — Adventure
//!
//! You may discard a card. If you do, draw a card. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft ee080733d592: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MerchantOfTheVale,
    PrintedShape::MerchantOfTheVale,
    &[
        Printed::MerchantOfTheVale.abilities(&[Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::discard(Filter::Any)],
        ))
        .effect(&draw(you(), 1))]),
        Printed::Haggle.abilities(&[Ability::spell().effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ]))]),
    ],
);
