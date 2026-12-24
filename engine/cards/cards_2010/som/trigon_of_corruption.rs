// Generated from the card store by `just card header`: notes go below the end marker.
//! Trigon of Corruption {4}
//! Artifact
//!
//! This artifact enters with three charge counters on it.
//! {B}{B}, {T}: Put a charge counter on this artifact.
//! {2}, {T}, Remove a charge counter from this artifact: Put a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (unread e492f055f0a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrigonOfCorruption
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(mana("{B}{B}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
    ])
    .card();
