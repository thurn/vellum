// Generated from the card store by `just card header`: notes go below the end marker.
//! Cradle to Grave {1}{B}
//! Instant
//!
//! Destroy target nonblack creature that entered this turn.
// End of the generated card header.
// Provisional (unread 507398090b79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CradleToGrave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
                Filter::EnteredThisTurn,
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
