// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo's Immobilizer {3}{U}
//! Artifact
//!
//! This artifact enters with four oil counters on it.
//! {T}, Remove an oil counter from this artifact: Tap target artifact or creature.
// End of the generated card header.
// Provisional (unread 080d18c4d03c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TamiyosImmobilizer
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(4),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Oil),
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
