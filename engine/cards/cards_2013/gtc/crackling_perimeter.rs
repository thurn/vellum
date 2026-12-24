// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackling Perimeter {1}{R}
//! Enchantment
//!
//! Tap an untapped Gate you control: This enchantment deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 318e840d5d57, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::CracklingPerimeter
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Subtype(Subtype::Gate), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(1),
    })])
    .card();
