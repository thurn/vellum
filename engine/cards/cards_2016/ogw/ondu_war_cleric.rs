// Generated from the card store by `just card header`: notes go below the end marker.
//! Ondu War Cleric {1}{W}
//! Creature — Human Cleric Ally, 2/2
//!
//! Cohort — {T}, Tap an untapped Ally you control: You gain 2 life.
// End of the generated card header.
// Provisional (unread a0dbecd9af04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::OnduWarCleric
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ]))
    .effect(&gain_life(you(), 2))])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card();
