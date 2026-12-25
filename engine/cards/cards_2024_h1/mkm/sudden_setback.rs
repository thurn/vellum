// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Setback {2}{U}{U}
//! Instant
//!
//! The owner of target spell or nonland permanent puts it on their choice of the top or bottom of
//! their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenSetback
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, nonland()))
        .effect(&put_into_library(target(), LibraryPosition::TopOrBottom))])
    .card();
