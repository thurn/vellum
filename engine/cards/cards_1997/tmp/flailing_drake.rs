// Generated from the card store by `just card header`: notes go below the end marker.
//! Flailing Drake {3}{G}
//! Creature — Drake, 2/3
//!
//! Flying
//! Whenever this creature blocks or becomes blocked by a creature, that creature gets +1/+1 until
//! end of turn.
// End of the generated card header.
// Provisional (unread 9132b315e809, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlailingDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        Objects::TriggeredOn,
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
