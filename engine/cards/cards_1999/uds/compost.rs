// Generated from the card store by `just card header`: notes go below the end marker.
//! Compost {1}{G}
//! Enchantment
//!
//! Whenever a black card is put into an opponent's graveyard from anywhere, you may draw a card.
// End of the generated card header.
// Provisional (unread 830e6a687591, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Compost
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                vellum_card::Subject::A(Filter::Colors(Colors::BLACK)),
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&may(you(), &draw(you(), 1)))])
    .card();
