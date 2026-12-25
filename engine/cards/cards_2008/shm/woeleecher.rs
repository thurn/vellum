// Generated from the card store by `just card header`: notes go below the end marker.
//! Woeleecher {5}{W}
//! Creature — Elemental, 3/5
//!
//! {W}, {T}: Remove a -1/-1 counter from target creature. If you do, you gain 2 life.
// End of the generated card header.
// Provisional (unread 2225f7820053, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Woeleecher
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                remove_counters(target(), CounterKind::MinusOne, 1),
                if_then(Condition::Did, &gain_life(you(), 2)),
            ]))],
    )
    .card();
