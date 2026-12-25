// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Sacrament {X}{W}{W}
//! Instant
//!
//! You gain twice X life. Put Sanguine Sacrament on the bottom of its owner's library.
// End of the generated card header.
// Provisional (unread e528659dc10e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanguineSacrament
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::X),
        },
        put_into_library(this(), LibraryPosition::Bottom),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
