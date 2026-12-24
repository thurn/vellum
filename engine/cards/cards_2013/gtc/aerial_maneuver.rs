// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Maneuver {1}{W}
//! Instant
//!
//! Target creature gets +1/+1 and gains flying and first strike until end of turn.
// End of the generated card header.
// Provisional (unread 8b067b1bd226, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialManeuver
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
