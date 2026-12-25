// Generated from the card store by `just card header`: notes go below the end marker.
//! Galecaster Colossus {5}{U}{U}
//! Creature — Giant Wizard, 5/6
//!
//! Tap an untapped Wizard you control: Return target nonland permanent you don't control to its
//! owner's hand.
// End of the generated card header.
// Provisional (unread d5b6be628ac4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::GalecasterColossus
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
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::Not(&Filter::Whose(&Players::You)),
        ]),
    ))
    .effect(&return_to_hand(target()))])
    .card();
