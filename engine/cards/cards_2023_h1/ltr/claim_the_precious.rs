// Generated from the card store by `just card header`: notes go below the end marker.
//! Claim the Precious {1}{B}{B}
//! Sorcery
//!
//! Destroy target creature. The Ring tempts you.
// End of the generated card header.
// Provisional (unread eabfd23ae468, rulings, ui): `just set debt` says what is left to settle.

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
