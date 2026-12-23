// Generated from the card store by `just card header`: notes go below the end marker.
//! Thermal Navigator {3}
//! Artifact Creature — Construct, 2/2
//!
//! Sacrifice an artifact: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft ad3ce3022b2e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThermalNavigator
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
