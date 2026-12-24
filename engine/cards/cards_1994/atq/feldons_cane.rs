// Generated from the card store by `just card header`: notes go below the end marker.
//! Feldon's Cane {1}
//! Artifact
//!
//! {T}, Exile this artifact: Shuffle your graveyard into your library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeldonsCane
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::TAP, CostPart::EXILE]))
            .effect(&shuffle_into(you(), graveyard_of(&Players::You))),
    ])
    .card();
