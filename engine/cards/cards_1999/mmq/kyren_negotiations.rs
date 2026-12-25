// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyren Negotiations {2}{R}{R}
//! Enchantment
//!
//! Tap an untapped creature you control: This enchantment deals 1 damage to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (unread c275d605e5e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::KyrenNegotiations
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&deal_damage_to_any_target(1))])
    .card();
