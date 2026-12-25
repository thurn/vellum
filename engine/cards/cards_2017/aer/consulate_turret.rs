// Generated from the card store by `just card header`: notes go below the end marker.
//! Consulate Turret {3}
//! Artifact
//!
//! {T}: You get {E} (an energy counter).
//! {T}, Pay {E}{E}{E}: This artifact deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread ffbfa0b9c619, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsulateTurret
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 3),
        ]))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
