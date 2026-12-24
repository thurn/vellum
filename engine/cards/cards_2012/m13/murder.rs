// Generated from the card store by `just card header`: notes go below the end marker.
//! Murder {1}{B}{B}
//! Instant
//!
//! Destroy target creature.
// End of the generated card header.
// Provisional (unread ee82e3837929, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Murder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
