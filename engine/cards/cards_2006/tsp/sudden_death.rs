// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Death {1}{B}{B}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Target creature gets -4/-4 until end of turn.
// End of the generated card header.
// Provisional (unread d2c76a4c6905, rulings, ui): `just set debt` says what is left to settle.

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
