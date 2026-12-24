// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise to the Challenge {1}{R}
//! Instant
//!
//! Target creature gets +2/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread de5fe25adf3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiseToTheChallenge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
