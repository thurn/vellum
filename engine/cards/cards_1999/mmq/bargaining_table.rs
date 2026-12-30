// Generated from the card store by `just card header`: notes go below the end marker.
//! Bargaining Table {5}
//! Artifact
//!
//! {X}, {T}: Draw a card. X is the number of cards in an opponent's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BargainingTable
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::GenericMana(&Amount::Count(&cards_in(
            Zone::Hand,
            &Players::ChosenForCost,
            Filter::Any,
        ))),
        CostPart::TAP,
    ]))
    .effect(&draw(you(), 1))])
    .card();
