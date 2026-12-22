// Generated from the card store by `just card header`: notes go below the end marker.
//! Gelectrode {1}{U}{R}
//! Creature — Weird, 0/1
//!
//! {T}: This creature deals 1 damage to any target.
//! Whenever you cast an instant or sorcery spell, you may untap this creature.
// End of the generated card header.
// Phase draft 8eb4ae2d34ee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gelectrode
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
