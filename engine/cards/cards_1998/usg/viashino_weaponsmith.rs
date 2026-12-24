// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Weaponsmith {3}{R}
//! Creature — Lizard, 2/2
//!
//! Whenever this creature becomes blocked by a creature, this creature gets +2/+2 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 6f874fe844ad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoWeaponsmith
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
