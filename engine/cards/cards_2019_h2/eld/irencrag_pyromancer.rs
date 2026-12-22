// Generated from the card store by `just card header`: notes go below the end marker.
//! Irencrag Pyromancer {2}{R}
//! Creature — Human Wizard, 0/4
//!
//! Whenever you draw your second card each turn, this creature deals 3 damage to any target.
// End of the generated card header.
// Phase draft 0ab64ebceb1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrencragPyromancer
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
