// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriekhorn {1}
//! Artifact
//!
//! This artifact enters with three charge counters on it.
//! {T}, Remove a charge counter from this artifact: Target player mills two cards.
// End of the generated card header.
// Provisional (unread f724da30459b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shriekhorn
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Charge),
        ]))
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 2)),
    ])
    .card();
