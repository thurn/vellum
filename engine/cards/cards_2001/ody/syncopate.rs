// Generated from the card store by `just card header`: notes go below the end marker.
//! Syncopate {X}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}. If that spell is countered this way, exile
//! it instead of putting it into its owner's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Syncopate
    .abilities(&[Ability::spell().target(&TargetSpec::spell()).effect(
        &unless_its_controller_pays(&counter_and_exile(target()), ManaCost::X),
    )])
    .card();
