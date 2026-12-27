// Generated from the card store by `just card header`: notes go below the end marker.
//! All Is Dust {7}
//! Kindred Sorcery — Eldrazi
//!
//! Each player sacrifices all permanents they control that are one or more colors.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AllIsDust
    .abilities(
        &[Ability::spell().effect(&sacrifice(permanents_controlled_by(
            &Players::EachPlayer,
            Filter::Colored,
        )))],
    )
    .card();
