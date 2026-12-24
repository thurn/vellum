// Generated from the card store by `just card header`: notes go below the end marker.
//! Icy Manipulator {4}
//! Artifact
//!
//! {1}, {T}: Tap target artifact, creature, or land.
// End of the generated card header.
// Provisional (unread b6035026acfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcyManipulator
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::LAND),
                ]),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
