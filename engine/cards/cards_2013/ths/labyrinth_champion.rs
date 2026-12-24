// Generated from the card store by `just card header`: notes go below the end marker.
//! Labyrinth Champion {3}{R}
//! Creature — Human Warrior, 2/2
//!
//! Heroic — Whenever you cast a spell that targets this creature, this creature deals 2 damage to
//! any target.
// End of the generated card header.
// Provisional (unread 9732ee42c1c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LabyrinthChampion
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
