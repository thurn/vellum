// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiketail Drake {3}{U}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! Sacrifice this creature: Counter target spell unless its controller pays {3}.
// End of the generated card header.
// Provisional (unread 0da011814ead, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiketailDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{3}")))])
    .card();
