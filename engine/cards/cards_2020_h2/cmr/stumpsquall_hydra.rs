// Generated from the card store by `just card header`: notes go below the end marker.
//! Stumpsquall Hydra {X}{G}{G}{G}
//! Creature — Hydra, 1/1
//!
//! When this creature enters, distribute X +1/+1 counters among it and any number of commanders.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StumpsquallHydra
    .abilities(&[when_enters(&Effect::DistributeCountersBy {
        objects: permanents(Filter::AnyOf(&[
            Filter::OneOf(&Objects::This),
            Filter::Commander,
        ])),
        kind: CounterKind::PlusOne,
        count: Amount::X,
    })])
    .card();
