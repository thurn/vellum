// Generated from the card store by `just card header`: notes go below the end marker.
//! O'aka, Traveling Merchant {1}{U}
//! Legendary Creature — Human Citizen, 1/2
//!
//! {T}, Remove a counter from a nonland permanent you control: Draw a card.
// End of the generated card header.
// Provisional (unread 8cd6f3b5c654, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, CostAction, Measure};

pub static CARD: CardDef = Printed::OakaTravelingMerchant
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::RemoveCounter(None),
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Not(&Filter::Types(Types::LAND)),
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ]))
    .effect(&draw(you(), 1))])
    .card();
