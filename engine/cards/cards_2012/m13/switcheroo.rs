// Generated from the card store by `just card header`: notes go below the end marker.
//! Switcheroo {4}{U}
//! Sorcery
//!
//! Exchange control of two target creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Switcheroo
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&exchange_control(nth_target(0), nth_target(1)))])
    .card();
