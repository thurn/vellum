// Generated from the card store by `just card header`: notes go below the end marker.
//! Irencrag Pyromancer {2}{R}
//! Creature — Human Wizard, 0/4
//!
//! Whenever you draw your second card each turn, this creature deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 0ab64ebceb1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrencragPyromancer
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
