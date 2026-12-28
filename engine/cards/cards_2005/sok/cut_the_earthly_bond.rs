// Generated from the card store by `just card header`: notes go below the end marker.
//! Cut the Earthly Bond {U}
//! Instant — Arcane
//!
//! Return target enchanted permanent to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutTheEarthlyBond
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Enchanted { ours: false }))
        .effect(&return_to_hand(target()))])
    .card();
