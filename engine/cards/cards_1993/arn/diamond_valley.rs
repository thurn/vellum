// Generated from the card store by `just card header`: notes go below the end marker.
//! Diamond Valley
//! Land
//!
//! {T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.
// End of the generated card header.
// Provisional (unread ce831f7746c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiamondValley
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
    ]))
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
