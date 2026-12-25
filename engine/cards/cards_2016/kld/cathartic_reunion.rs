// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathartic Reunion {1}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard two cards.
//! Draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatharticReunion
    .additional_cost(&[CostPart::Chosen(
        CostAction::Discard,
        Chosen {
            zone: Zone::Hand,
            filter: Filter::Any,
            other: false,
            measure: Measure::Count(2),
        },
    )])
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();
