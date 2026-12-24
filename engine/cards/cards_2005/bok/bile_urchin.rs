// Generated from the card store by `just card header`: notes go below the end marker.
//! Bile Urchin {B}
//! Creature — Spirit, 1/1
//!
//! Sacrifice this creature: Target player loses 1 life.
// End of the generated card header.
// Provisional (unread a9462aef7fcc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BileUrchin
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 1))])
    .card();
