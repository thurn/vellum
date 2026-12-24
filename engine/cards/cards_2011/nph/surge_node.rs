// Generated from the card store by `just card header`: notes go below the end marker.
//! Surge Node {1}
//! Artifact
//!
//! This artifact enters with six charge counters on it.
//! {1}, {T}, Remove a charge counter from this artifact: Put a charge counter on target artifact.
// End of the generated card header.
// Provisional (unread d20146e512a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgeNode
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(6),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&add_counters(target(), CounterKind::Charge, 1)),
    ])
    .card();
