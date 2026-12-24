// Generated from the card store by `just card header`: notes go below the end marker.
//! Wind Dancer {1}{U}
//! Creature — Faerie, 1/1
//!
//! Flying
//! {T}: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread bef32ae4f32a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindDancer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
