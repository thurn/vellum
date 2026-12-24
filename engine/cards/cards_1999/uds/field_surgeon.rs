// Generated from the card store by `just card header`: notes go below the end marker.
//! Field Surgeon {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Tap an untapped creature you control: Prevent the next 1 damage that would be dealt to target
//! creature this turn.
// End of the generated card header.
// Provisional (unread 920aaecf720d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::FieldSurgeon
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::creature())
    .effect(&prevent_next_damage(Recipients::Permanents(target()), 1))])
    .card();
