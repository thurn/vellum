// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirk Fire Marshal {3}{R}{R}
//! Creature — Goblin, 2/2
//!
//! Protection from red
//! Tap five untapped Goblins you control: This creature deals 10 damage to each creature and each
//! player.
// End of the generated card header.
// Provisional (unread 52c2f47097c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SkirkFireMarshal
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(5),
            },
        )]))
        .effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(10),
        }),
    ])
    .card();
