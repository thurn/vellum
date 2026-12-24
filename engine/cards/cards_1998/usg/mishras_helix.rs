// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Helix {5}
//! Artifact
//!
//! {X}, {T}: Tap X target lands.
// End of the generated card header.
// Phase draft 7ef0e4bf6f12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasHelix
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
