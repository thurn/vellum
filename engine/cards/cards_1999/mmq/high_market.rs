// Generated from the card store by `just card header`: notes go below the end marker.
//! High Market
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice a creature: You gain 1 life.
// End of the generated card header.
// Provisional (unread c18e2c98461c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighMarket
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ]))
        .effect(&gain_life(you(), 1)),
    ])
    .card();
