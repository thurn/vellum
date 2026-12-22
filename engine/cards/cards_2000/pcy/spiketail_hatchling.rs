// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiketail Hatchling {1}{U}
//! Creature — Drake, 1/1
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Sacrifice this creature: Counter target spell unless its controller pays {1}.
// End of the generated card header.
// Phase draft f544d6a36902: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiketailHatchling
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .card();
