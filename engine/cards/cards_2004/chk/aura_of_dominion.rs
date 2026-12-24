// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura of Dominion {U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}, Tap an untapped creature you control: Untap enchanted creature.
// End of the generated card header.
// Provisional (unread 61b84bf8b06e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::AuraOfDominion
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            )],
        ))
        .effect(&Effect::Untap(Objects::AttachedTo)),
    ])
    .card();
