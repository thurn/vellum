// Generated from the card store by `just card header`: notes go below the end marker.
//! Azami, Lady of Scrolls {2}{U}{U}{U}
//! Legendary Creature — Human Wizard, 0/2
//!
//! Tap an untapped Wizard you control: Draw a card.
// End of the generated card header.
// Provisional (unread 1b5a98181c12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::AzamiLadyOfScrolls
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Wizard),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .effect(&draw(you(), 1))])
    .card();
