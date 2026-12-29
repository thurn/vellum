// Generated from the card store by `just card header`: notes go below the end marker.
//! She-Hulk, Wallbreaker {5}{R}
//! Legendary Creature — Gamma Hero, 5/5
//!
//! Trample
//! Other Heroes you control have trample.
//! Whenever a Hero you control becomes blocked, put a +1/+1 counter on that Hero for each creature
//! blocking it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Hero),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SheHulkWallbreaker
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Hero),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&Effect::AddCounters {
            objects: that_card(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &that_card()),
            ]))),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
