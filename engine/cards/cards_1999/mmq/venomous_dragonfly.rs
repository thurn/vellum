// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomous Dragonfly {3}{G}
//! Creature — Insect, 1/1
//!
//! Flying
//! Whenever this creature blocks or becomes blocked by a creature, destroy that creature at end of
//! combat.
// End of the generated card header.
// Provisional (unread 6081a7e62a69, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomousDragonfly
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
        )
        .effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::Carried)),
    ])
    .card();
