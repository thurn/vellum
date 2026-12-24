// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiketail Drakeling {1}{U}{U}
//! Creature — Drake, 2/2
//!
//! Flying
//! Sacrifice this creature: Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Provisional (unread 5a39a6a30e74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiketailDrakeling
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .card();
