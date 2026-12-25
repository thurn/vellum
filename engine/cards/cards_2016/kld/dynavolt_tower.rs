// Generated from the card store by `just card header`: notes go below the end marker.
//! Dynavolt Tower {3}
//! Artifact
//!
//! Whenever you cast an instant or sorcery spell, you get {E}{E} (two energy counters).
//! {T}, Pay {E}{E}{E}{E}{E}: This artifact deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 9c0281f7022f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DynavoltTower
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 5),
        ]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
