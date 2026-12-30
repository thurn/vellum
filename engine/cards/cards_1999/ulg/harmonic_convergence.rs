// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmonic Convergence {2}{G}
//! Instant
//!
//! Put all enchantments on top of their owners' libraries.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarmonicConvergence
    .abilities(&[Ability::spell().effect(&put_into_library(
        permanents(Filter::Types(Types::ENCHANTMENT)),
        LibraryPosition::TopOwnerOrder,
    ))])
    .card();
