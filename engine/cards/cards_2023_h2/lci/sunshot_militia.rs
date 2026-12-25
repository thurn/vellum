// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunshot Militia {1}{R}
//! Creature — Human Soldier, 1/3
//!
//! Tap two untapped artifacts and/or creatures you control: This creature deals 1 damage to each
//! opponent. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SunshotMilitia
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .as_a_sorcery()
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(1),
    })])
    .card();
