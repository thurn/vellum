// Generated from the card store by `just card header`: notes go below the end marker.
//! Dross Hopper {1}{B}
//! Creature — Phyrexian Insect Horror, 2/1
//!
//! Sacrifice a creature: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 46c4f42db572: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrossHopper
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
