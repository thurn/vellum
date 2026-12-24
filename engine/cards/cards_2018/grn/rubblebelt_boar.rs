// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblebelt Boar {3}{R}
//! Creature — Boar, 3/3
//!
//! When this creature enters, target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a8332997d2ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubblebeltBoar
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
