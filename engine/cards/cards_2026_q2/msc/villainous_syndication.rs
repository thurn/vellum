// Generated from the card store by `just card header`: notes go below the end marker.
//! Villainous Syndication {1}{B}
//! Enchantment — Plan
//!
//! Tap an untapped Villain you control: Mill a card. Put a plan counter on this enchantment.
//! Activate only as a sorcery. (To mill a card, put the top card of your library into your
//! graveyard.)
//! When the fourth plan counter is put on this enchantment, sacrifice it. When you do, return
//! target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::VillainousSyndication
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Villain),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .as_a_sorcery()
        .effect(&sequence(&[
            mill(you(), 1),
            add_counters(this(), CounterKind::Plan, 1),
        ])),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Plan,
            4,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
