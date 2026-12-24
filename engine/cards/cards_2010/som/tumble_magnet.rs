// Generated from the card store by `just card header`: notes go below the end marker.
//! Tumble Magnet {3}
//! Artifact
//!
//! This artifact enters with three charge counters on it.
//! {T}, Remove a charge counter from this artifact: Tap target artifact or creature.
// End of the generated card header.
// Provisional (unread 6733c83ac194, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TumbleMagnet
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Charge),
        ]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&Effect::Tap(target())),
    ])
    .card();
