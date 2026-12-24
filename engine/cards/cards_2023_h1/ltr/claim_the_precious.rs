// Generated from the card store by `just card header`: notes go below the end marker.
//! Claim the Precious {1}{B}{B}
//! Sorcery
//!
//! Destroy target creature. The Ring tempts you.
// End of the generated card header.
// Phase draft eabfd23ae468: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClaimThePrecious
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), ring_tempts(you())]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
