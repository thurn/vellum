// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirling Strike {1}{R}
//! Instant
//!
//! Target creature gets +2/+0 and gains first strike and trample until end of turn.
// End of the generated card header.
// Provisional (unread 92c641e0919a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlingStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
