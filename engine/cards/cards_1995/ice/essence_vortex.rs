// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Vortex {1}{U}{B}
//! Instant
//!
//! Destroy target creature unless its controller pays life equal to its toughness. A creature
//! destroyed this way can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceVortex
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&unless(
            &destroy_without_regeneration(target()),
            controller_of(target()),
            Cost::of_parts(&[CostPart::LifeFor(&Amount::Toughness(target()))]),
        ))])
    .card();
