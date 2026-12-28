// Generated from the card store by `just card header`: notes go below the end marker.
//! We Say Thee Nay! {1}{U}
//! Instant — Arcane
//!
//! Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 2 or more.)
//! Counter target spell unless its controller pays {2}. Counter that spell unless its controller
//! pays {4} instead if this spell was cast using teamwork.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeSayTheeNay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_else(
            Condition::Paid(CastingKind::Teamwork),
            &unless_its_controller_pays(&counter(target()), mana("{4}")),
            &unless_its_controller_pays(&counter(target()), mana("{2}")),
        ))])
    .casting(&[CastingOption::Teamwork(2)])
    .card();
