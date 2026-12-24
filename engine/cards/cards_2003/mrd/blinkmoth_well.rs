// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinkmoth Well
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Tap target noncreature artifact.
// End of the generated card header.
// Provisional (unread 414e5418b01c, rulings, ui): `just set debt` says what is left to settle.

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
