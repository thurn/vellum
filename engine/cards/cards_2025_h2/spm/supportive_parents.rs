// Generated from the card store by `just card header`: notes go below the end marker.
//! Supportive Parents {2}{G}
//! Creature — Human Citizen, 3/3
//!
//! Tap two untapped creatures you control: Add one mana of any color.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SupportiveParents
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        )]),
        ManaSet::any_color(1),
    )])
    .card();
