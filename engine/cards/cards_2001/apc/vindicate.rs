// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindicate {1}{W}{B}
//! Sorcery
//!
//! Destroy target permanent.
// End of the generated card header.
// Provisional (unread 73734fa53e18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vindicate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&destroy(target()))])
    .card();
