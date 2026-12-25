// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestor's Prophet {4}{W}
//! Creature — Human Cleric, 1/5
//!
//! Tap five untapped Clerics you control: You gain 10 life.
// End of the generated card header.
// Provisional (unread 858db10e6d1c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::AncestorsProphet
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Cleric),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(5),
        },
    )]))
    .effect(&gain_life(you(), 10))])
    .card();
