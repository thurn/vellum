// Generated from the card store by `just card header`: notes go below the end marker.
//! Havi, the All-Father {3}{R}{G}{W}
//! Legendary Creature — God Warrior, 6/6
//!
//! Havi has indestructible as long as there are four or more historic cards in your graveyard.
//! (Artifacts, legendaries, and Sagas are historic.)
//! Sage Project — Whenever Havi or another legendary creature you control dies, return target
//! legendary creature card with lesser mana value from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Supertypes(Supertypes::LEGENDARY),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::HaviTheAllFather
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Historic)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&DIES)
            .target(
                &TargetSpec::graveyard_card(Filter::All(&[
                    creature(),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                    yours(),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::LessThan,
                        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
                    ),
                ]))
                .other_than_that(),
            )
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .flavor_words(&[FlavorWord::new(1, "Sage Project")])
    .card();
