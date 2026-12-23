// Generated from the card store by `just card header`: notes go below the end marker.
//! Dockside Chef {B}
//! Enchantment Creature — Human Citizen, 1/2
//!
//! {1}{B}, Sacrifice an artifact or creature: Draw a card.
// End of the generated card header.
// Phase draft 123354a7bd93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DocksideChef
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))],
    ))
    .effect(&draw(you(), 1))])
    .card();
