// Generated from the card store by `just card header`: notes go below the end marker.
//! Labyrinth Minotaur {3}{U}
//! Creature — Minotaur, 1/4
//!
//! Whenever this creature blocks a creature, that creature doesn't untap during its controller's
//! next untap step.
// End of the generated card header.
// Provisional (unread e119e5654e55, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LabyrinthMinotaur
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .effect(&skip_next_untap(Objects::TriggeredOn)),
    ])
    .card();
