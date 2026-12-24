// Generated from the card store by `just card header`: notes go below the end marker.
//! Oasis
//! Land
//!
//! {T}: Prevent the next 1 damage that would be dealt to target creature this turn.
// End of the generated card header.
// Provisional (unread 01d44569d4a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oasis
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&prevent_next_damage(Recipients::Permanents(target()), 1))])
    .card();
