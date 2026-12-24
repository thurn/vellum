// Generated from the card store by `just card header`: notes go below the end marker.
//! Ceremonious Rejection {U}
//! Instant
//!
//! Counter target colorless spell.
// End of the generated card header.
// Provisional (unread 8f929f50f880, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CeremoniousRejection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, Filter::Colorless))
        .effect(&counter(target()))])
    .card();
