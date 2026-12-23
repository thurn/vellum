// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexia's Core
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice an artifact: You gain 1 life.
// End of the generated card header.
// Phase draft 8aff5afd3c72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexiasCore
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .effect(&gain_life(you(), 1)),
    ])
    .card();
