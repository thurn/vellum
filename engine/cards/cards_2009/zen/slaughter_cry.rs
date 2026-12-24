// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughter Cry {2}{R}
//! Instant
//!
//! Target creature gets +3/+0 and gains first strike until end of turn. (It deals combat damage
//! before creatures without first strike.)
// End of the generated card header.
// Provisional (unread f4a681729432, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlaughterCry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
