// Generated from the card store by `just card header`: notes go below the end marker.
//! Solstice Zealot {2}{W}
//! Creature — Rhino Cleric, 2/3
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! {T}, Pay {E}: Tap target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolsticeZealot
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 1),
        ]))
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target())),
    ])
    .card();
