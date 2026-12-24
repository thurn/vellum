// Generated from the card store by `just card header`: notes go below the end marker.
//! Terminate {B}{R}
//! Instant
//!
//! Destroy target creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 6eacd2977417, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Terminate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy_without_regeneration(target()))])
    .card();
