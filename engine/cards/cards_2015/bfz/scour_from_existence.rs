// Generated from the card store by `just card header`: notes go below the end marker.
//! Scour from Existence {7}
//! Instant
//!
//! Exile target permanent.
// End of the generated card header.
// Provisional (unread 68bd6fb0cbed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourFromExistence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&exile(target()))])
    .card();
