// Generated from the card store by `just card header`: notes go below the end marker.
//! Distorting Lens {2}
//! Artifact
//!
//! {T}: Target permanent becomes the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 683b812eba3a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistortingLens
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
            Duration::EndOfTurn,
        ))])
    .card();
