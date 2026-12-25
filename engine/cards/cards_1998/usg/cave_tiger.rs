// Generated from the card store by `just card header`: notes go below the end marker.
//! Cave Tiger {2}{G}
//! Creature — Cat, 2/2
//!
//! Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread d51ef16969bb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaveTiger
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
