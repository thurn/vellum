// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowner of Secrets {2}{U}
//! Creature — Merfolk Wizard, 1/3
//!
//! Tap an untapped Merfolk you control: Target player mills a card.
// End of the generated card header.
// Provisional (unread 42ba36db6800, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::DrownerOfSecrets
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::player())
    .effect(&mill(target_player(), 1))])
    .card();
