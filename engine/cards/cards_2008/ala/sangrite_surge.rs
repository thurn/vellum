// Generated from the card store by `just card header`: notes go below the end marker.
//! Sangrite Surge {4}{R}{G}
//! Sorcery
//!
//! Target creature gets +3/+3 and gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread e37a7cdecf94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SangriteSurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
