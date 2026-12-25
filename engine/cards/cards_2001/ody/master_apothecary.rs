// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Apothecary {W}{W}{W}
//! Creature — Human Cleric, 2/2
//!
//! Tap an untapped Cleric you control: Prevent the next 2 damage that would be dealt to any target
//! this turn.
// End of the generated card header.
// Provisional (unread 2d9841cec513, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::MasterApothecary
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Cleric),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::any_target())
    .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2))])
    .card();
