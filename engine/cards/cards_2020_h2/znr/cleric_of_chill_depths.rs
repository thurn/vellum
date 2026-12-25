// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleric of Chill Depths {1}{U}
//! Creature — Merfolk Cleric, 1/3
//!
//! Whenever this creature blocks a creature, that creature doesn't untap during its controller's
//! next untap step.
// End of the generated card header.
// Provisional (unread 633b7b1580ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClericOfChillDepths
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .effect(&skip_next_untap(Objects::TriggeredOn)),
    ])
    .card();
