// Generated from the card store by `just card header`: notes go below the end marker.
//! Dissipate {1}{U}{U}
//! Instant
//!
//! Counter target spell. If that spell is countered this way, exile it instead of putting it into
//! its owner's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dissipate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter_and_exile(target()))])
    .card();
