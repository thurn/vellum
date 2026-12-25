// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrenton Medic {4}{W}
//! Creature — Kithkin Cleric, 0/4
//!
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
//! Put a -1/-1 counter on this creature: Untap this creature.
// End of the generated card header.
// Provisional (unread f8e9c4bf6a1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BarrentonMedic
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::PutCounters(
            CounterKind::MinusOne,
            1,
        ))]))
        .effect(&Effect::Untap(this())),
    ])
    .card();
