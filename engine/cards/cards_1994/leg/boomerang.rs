// Generated from the card store by `just card header`: notes go below the end marker.
//! Boomerang {U}{U}
//! Instant
//!
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 648f604fd2e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boomerang
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&return_to_hand(target()))])
    .card();
