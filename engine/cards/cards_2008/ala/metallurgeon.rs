// Generated from the card store by `just card header`: notes go below the end marker.
//! Metallurgeon {1}{W}
//! Artifact Creature — Human Artificer, 1/2
//!
//! {W}, {T}: Regenerate target artifact.
// End of the generated card header.
// Provisional (unread 88a44682bbc0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Metallurgeon
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&regenerate(target()))],
    )
    .card();
