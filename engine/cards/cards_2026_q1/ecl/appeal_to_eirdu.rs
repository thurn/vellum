// Generated from the card store by `just card header`: notes go below the end marker.
//! Appeal to Eirdu {3}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! One or two target creatures each get +2/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 52b8810bebc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AppealToEirdu
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
