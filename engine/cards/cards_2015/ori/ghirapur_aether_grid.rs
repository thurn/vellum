// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghirapur Aether Grid {2}{R}
//! Enchantment
//!
//! Tap two untapped artifacts you control: This enchantment deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 198b9fcf6cd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::GhirapurAetherGrid
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
