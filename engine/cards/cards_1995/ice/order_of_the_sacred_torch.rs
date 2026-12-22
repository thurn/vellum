// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of the Sacred Torch {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! {T}, Pay 1 life: Counter target black spell.
// End of the generated card header.
// Phase draft c8d3d42bb067: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrderOfTheSacredTorch
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Colors(Colors::BLACK),
            ))
            .effect(&counter(target())),
    ])
    .card();
