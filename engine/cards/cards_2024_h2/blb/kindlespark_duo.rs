// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindlespark Duo {2}{R}
//! Creature — Lizard Otter, 1/3
//!
//! {T}: This creature deals 1 damage to target opponent.
//! Whenever you cast a noncreature spell, untap this creature.
// End of the generated card header.
// Phase draft 1ae8430a11cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KindlesparkDuo
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1)),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&Effect::Untap(this())),
    ])
    .card();
