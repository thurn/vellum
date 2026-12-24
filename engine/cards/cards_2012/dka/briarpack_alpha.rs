// Generated from the card store by `just card header`: notes go below the end marker.
//! Briarpack Alpha {3}{G}
//! Creature — Wolf, 3/3
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread aefb78316bbd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BriarpackAlpha
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
