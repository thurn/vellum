// Generated from the card store by `just card header`: notes go below the end marker.
//! Retaliate {2}{W}{W}
//! Instant
//!
//! Destroy all creatures that dealt damage to you this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Retaliate
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        creature(),
        Filter::DealtDamageToYouThisTurn,
    ]))))])
    .card();
