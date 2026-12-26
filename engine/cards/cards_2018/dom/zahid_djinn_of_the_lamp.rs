// Generated from the card store by `just card header`: notes go below the end marker.
//! Zahid, Djinn of the Lamp {4}{U}{U}
//! Legendary Creature — Djinn, 5/6
//!
//! You may pay {3}{U} and tap an untapped artifact you control rather than pay this spell's mana
//! cost.
//! Flying
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ZahidDjinnOfTheLamp
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: mana("{3}{U}"),
        parts: &[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )],
    }])
    .card();
