// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncaged Fury {2}{R}
//! Instant
//!
//! Target creature gets +1/+1 and gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread 122872681f4e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncagedFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
