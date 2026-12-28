// Generated from the card store by `just card header`: notes go below the end marker.
//! Arwen, Weaver of Hope {1}{G}{G}
//! Legendary Creature — Elf Noble, 2/1
//!
//! Each other creature you control enters with a number of additional +1/+1 counters on it equal to
//! Arwen's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArwenWeaverOfHope
    .abilities(&[Ability::replacing(
        &Replacement::others_enter_with_counters(
            &Filter::All(&[creature(), yours()]),
            CounterKind::PlusOne,
            &Amount::Toughness(Objects::This),
        ),
    )])
    .card();
