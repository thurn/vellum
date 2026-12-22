// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Pyromancer {2}{R}
//! Creature — Elemental Shaman, 0/1
//!
//! {T}: This creature deals 1 damage to target player or planeswalker.
//! Whenever you cast a red spell, you may untap this creature.
// End of the generated card header.
// Phase draft eb742fbb48b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderPyromancer
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
