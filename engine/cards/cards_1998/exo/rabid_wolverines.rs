// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabid Wolverines {3}{G}{G}
//! Creature — Wolverine, 4/4
//!
//! Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 4dbc33e5c7f0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RabidWolverines
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
