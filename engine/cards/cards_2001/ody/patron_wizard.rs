// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron Wizard {U}{U}{U}
//! Creature — Human Wizard, 2/2
//!
//! Tap an untapped Wizard you control: Counter target spell unless its controller pays {1}.
// End of the generated card header.
// Provisional (unread 27ab5cdc0ae3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::PatronWizard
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
    .target(&TargetSpec::spell())
    .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .card();
