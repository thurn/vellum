// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Tower
//! Legendary Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice a creature: Add {B}{B}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianTower
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ]),
            ManaSet::of(ManaColor::Black, 2),
        ),
    ])
    .card();
