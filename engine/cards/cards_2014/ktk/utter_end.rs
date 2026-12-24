// Generated from the card store by `just card header`: notes go below the end marker.
//! Utter End {2}{W}{B}
//! Instant
//!
//! Exile target nonland permanent.
// End of the generated card header.
// Provisional (unread 5facf6b2f9ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtterEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&exile(target()))])
    .card();
