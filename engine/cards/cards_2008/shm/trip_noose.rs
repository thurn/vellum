// Generated from the card store by `just card header`: notes go below the end marker.
//! Trip Noose {2}
//! Artifact
//!
//! {2}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 4ed6ce68ed35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TripNoose
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
