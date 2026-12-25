// Generated from the card store by `just card header`: notes go below the end marker.
//! Diversionary Tactics {3}{W}
//! Enchantment
//!
//! Tap two untapped creatures you control: Tap target creature.
// End of the generated card header.
// Provisional (unread 4362905856e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::DiversionaryTactics
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .target(&TargetSpec::creature())
    .effect(&Effect::Tap(target()))])
    .card();
