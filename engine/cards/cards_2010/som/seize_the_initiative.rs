// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize the Initiative {W}
//! Instant
//!
//! Target creature gets +1/+1 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 0f80b626f4c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeizeTheInitiative
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
