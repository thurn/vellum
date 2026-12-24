// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnage Altar {2}
//! Artifact
//!
//! {3}, Sacrifice a creature: Draw a card.
// End of the generated card header.
// Provisional (unread 2dba787272a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnageAltar
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&draw(you(), 1))])
    .card();
