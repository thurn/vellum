// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandsower {3}{W}
//! Creature — Spirit, 1/3
//!
//! Tap three untapped creatures you control: Tap target creature.
// End of the generated card header.
// Provisional (unread 16095b1f6fbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::Sandsower
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(3),
        },
    )]))
    .target(&TargetSpec::creature())
    .effect(&Effect::Tap(target()))])
    .card();
