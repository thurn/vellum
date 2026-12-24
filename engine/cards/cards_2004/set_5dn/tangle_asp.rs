// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangle Asp {1}{G}
//! Creature — Snake, 1/2
//!
//! Whenever this creature blocks or becomes blocked by a creature, destroy that creature at end of
//! combat.
// End of the generated card header.
// Provisional (unread 2e1049f37d80, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TangleAsp
    .abilities(&[
        Ability::triggered(
            &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
        )
        .effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::Carried)),
    ])
    .card();
