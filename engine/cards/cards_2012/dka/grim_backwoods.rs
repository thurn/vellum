// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Backwoods
//! Land
//!
//! {T}: Add {C}.
//! {2}{B}{G}, {T}, Sacrifice a creature: Draw a card.
// End of the generated card header.
// Provisional (unread 980141663883, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimBackwoods
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{2}{B}{G}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
