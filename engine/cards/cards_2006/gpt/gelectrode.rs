// Generated from the card store by `just card header`: notes go below the end marker.
//! Gelectrode {1}{U}{R}
//! Creature — Weird, 0/1
//!
//! {T}: This creature deals 1 damage to any target.
//! Whenever you cast an instant or sorcery spell, you may untap this creature.
// End of the generated card header.
// Provisional (unread 8eb4ae2d34ee, rulings, ui): `just set debt` says what is left to settle.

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
