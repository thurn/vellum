// Generated from the card store by `just card header`: notes go below the end marker.
//! Matopi Golem {5}
//! Artifact Creature — Golem, 3/3
//!
//! {1}: Regenerate this creature. When it regenerates this way, put a -1/-1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MatopiGolem
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&regenerate_then(this(), 1)),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&add_counters(
            this(),
            CounterKind::MinusOne,
            1,
        )),
    ])
    .card();
