// Generated from the card store by `just card header`: notes go below the end marker.
//! Trigon of Thought {5}
//! Artifact
//!
//! This artifact enters with three charge counters on it.
//! {U}{U}, {T}: Put a charge counter on this artifact.
//! {2}, {T}, Remove a charge counter from this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 857bcf46a1d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrigonOfThought
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
