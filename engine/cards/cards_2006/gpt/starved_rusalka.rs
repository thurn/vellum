// Generated from the card store by `just card header`: notes go below the end marker.
//! Starved Rusalka {G}
//! Creature — Spirit, 1/1
//!
//! {G}, Sacrifice a creature: You gain 1 life.
// End of the generated card header.
// Provisional (unread 3d32b68588cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarvedRusalka
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&gain_life(you(), 1))])
    .card();
