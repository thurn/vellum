// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinkmoth Well
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Tap target noncreature artifact.
// End of the generated card header.
// Phase draft 414e5418b01c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlinkmothWell
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
