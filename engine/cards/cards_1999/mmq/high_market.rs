// Generated from the card store by `just card header`: notes go below the end marker.
//! High Market
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice a creature: You gain 1 life.
// End of the generated card header.
// Phase draft c18e2c98461c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
