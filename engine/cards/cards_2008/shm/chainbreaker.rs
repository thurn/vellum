// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainbreaker {2}
//! Artifact Creature — Scarecrow, 3/3
//!
//! This creature enters with two -1/-1 counters on it.
//! {3}, {T}: Remove a -1/-1 counter from target creature.
// End of the generated card header.
// Provisional (unread 3ac25f181d37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chainbreaker
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&remove_counters(target(), CounterKind::MinusOne, 1)),
    ])
    .card();
