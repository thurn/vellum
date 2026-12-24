// Generated from the card store by `just card header`: notes go below the end marker.
//! Trigon of Mending {2}
//! Artifact
//!
//! This artifact enters with three charge counters on it.
//! {W}{W}, {T}: Put a charge counter on this artifact.
//! {2}, {T}, Remove a charge counter from this artifact: Target player gains 3 life.
// End of the generated card header.
// Provisional (unread d4256fa81486, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrigonOfMending
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .target(&TargetSpec::player())
        .effect(&gain_life(target_player(), 3)),
    ])
    .card();
