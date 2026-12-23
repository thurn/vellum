// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Backwoods
//! Land
//!
//! {T}: Add {C}.
//! {2}{B}{G}, {T}, Sacrifice a creature: Draw a card.
// End of the generated card header.
// Phase draft 980141663883: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
