// Generated from the card store by `just card header`: notes go below the end marker.
//! Catapult Squad {1}{W}
//! Creature — Human Soldier, 2/1
//!
//! Tap two untapped Soldiers you control: This creature deals 2 damage to target attacking or
//! blocking creature.
// End of the generated card header.
// Provisional (unread 911d7fc98a95, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::CatapultSquad
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Soldier),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
        ]),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(2),
    })])
    .card();
