// Generated from the card store by `just card header`: notes go below the end marker.
//! Wheel and Deal {3}{U}
//! Instant
//!
//! Any number of target opponents each discard their hands, then draw seven cards.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::WheelAndDeal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent().range(0, u8::MAX))
        .effect(&sequence(&[
            discard_cards(hand_of(&Players::Target(SpecIx::new(0)))),
            Effect::Draw {
                player: Players::Target(SpecIx::new(0)),
                count: Amount::Fixed(7),
            },
            draw(you(), 1),
        ]))])
    .card();
