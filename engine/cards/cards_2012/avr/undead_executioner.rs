// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Executioner {3}{B}
//! Creature — Zombie, 2/2
//!
//! When this creature dies, you may have target creature get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 503c27b14b0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndeadExecutioner
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
