// Generated from the card store by `just card header`: notes go below the end marker.
//! Titans' Vanguard {3}{R}{G}
//! Creature — Eldrazi, 5/5
//!
//! Devoid (This card has no color.)
//! When you cast this spell and whenever this creature attacks, put a +1/+1 counter on each
//! colorless creature you control.
//! Trample
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_OR_ATTACKS: Trigger = Trigger::CAST.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::TitansVanguard
    .keywords(Keywords::DEVOID.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&CAST_OR_ATTACKS)
        .in_zones(ZoneSet::STACK.union(ZoneSet::BATTLEFIELD))
        .effect(&add_counters(
            permanents(Filter::All(&[creature(), yours(), Filter::Colorless])),
            CounterKind::PlusOne,
            1,
        ))])
    .card();
