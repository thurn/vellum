// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Hydra {4}{R}
//! Creature — Hydra, 5/1
//!
//! Fading 5 (This creature enters with five fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! {1}, Remove a fade counter from this creature: It deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 815820d920c8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientHydra
    .abilities(&[
        Ability::fading(5),
        Ability::fading_upkeep(),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::Fade)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
