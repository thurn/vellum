// Generated from the card store by `just card header`: notes go below the end marker.
//! Dracosaur Auxiliary {4}{R}{R}
//! Creature — Dinosaur Dragon Mount, 4/4
//!
//! Flying, haste
//! Whenever this creature attacks while saddled, it deals 2 damage to any target.
//! Saddle 3 (Tap any number of other creatures you control with total power 3 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DracosaurAuxiliary
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::saddle(3),
    ])
    .card();
