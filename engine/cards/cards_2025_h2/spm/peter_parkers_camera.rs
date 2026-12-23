// Generated from the card store by `just card header`: notes go below the end marker.
//! Peter Parker's Camera {1}
//! Artifact
//!
//! This artifact enters with three film counters on it.
//! {2}, {T}, Remove a film counter from this artifact: Copy target activated or triggered ability
//! you control. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeterParkersCamera
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Film,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Film)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Ability,
            Filter::Whose(&Players::You),
        ))
        .effect(&copy_spell(target())),
    ])
    .card();
