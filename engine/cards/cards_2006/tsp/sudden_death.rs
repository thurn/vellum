// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Death {1}{B}{B}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Target creature gets -4/-4 until end of turn.
// End of the generated card header.
// Phase draft d2c76a4c6905: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenDeath
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
