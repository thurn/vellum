// Generated from the card store by `just card header`: notes go below the end marker.
//! Quarry Hauler {3}{G}
//! Creature — Camel, 4/3
//!
//! When this creature enters, for each kind of counter on target permanent, put another counter of
//! that kind on it or remove one from it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuarryHauler
    .abilities(&[
        when_enters(&Effect::Choice(ChoiceEffect::AdjustEachCounterKind {
            on: target(),
        }))
        .target(&TargetSpec::permanent(Filter::Any)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
