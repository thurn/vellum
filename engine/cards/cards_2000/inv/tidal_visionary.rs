// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Visionary {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {T}: Target creature becomes the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread fc43a2c52a56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalVisionary
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
            Duration::EndOfTurn,
        ))])
    .card();
