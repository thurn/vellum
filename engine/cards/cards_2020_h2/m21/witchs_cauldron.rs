// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch's Cauldron {B}
//! Artifact
//!
//! {1}{B}, {T}, Sacrifice a creature: You gain 1 life and draw a card.
// End of the generated card header.
// Phase draft 957000d38849: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchsCauldron
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)]))])
    .card();
