// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Justice {W}
//! Instant
//!
//! Until end of turn, target creature gets +1/+0 and gains first strike and lifelink.
// End of the generated card header.
// Provisional (unread 1c16ff240170, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftJustice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
