// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Monarch {2}{R}{R}
//! Creature — Kavu, 3/3
//!
//! Kavu creatures have trample.
//! Whenever another Kavu enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 159c6c0b480e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuMonarch
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Kavu),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::Another(Filter::Subtype(Subtype::Kavu)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
