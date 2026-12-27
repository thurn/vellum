// Generated from the card store by `just card header`: notes go below the end marker.
//! Leech Bonder {2}{U}
//! Creature — Merfolk Soldier, 3/3
//!
//! This creature enters with two -1/-1 counters on it.
//! {U}, {Q}: Move a counter from target creature onto a second target creature. ({Q} is the untap
//! symbol.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeechBonder
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::UNTAP]))
            .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
            .effect(&move_any_counter(target(), nth_target(1))),
    ])
    .card();
