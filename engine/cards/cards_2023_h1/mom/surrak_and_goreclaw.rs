// Generated from the card store by `just card header`: notes go below the end marker.
//! Surrak and Goreclaw {4}{G}{G}
//! Legendary Creature — Human Bear, 6/5
//!
//! Trample
//! Other creatures you control have trample.
//! Whenever another nontoken creature you control enters, put a +1/+1 counter on it. It gains haste
//! until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SurrakAndGoreclaw
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            add_counters(that_card(), CounterKind::PlusOne, 1),
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It), (1, Reference::It)])])
    .card();
