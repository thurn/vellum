// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurification {2}{W}{W}
//! Enchantment
//!
//! Whenever a creature deals damage to you, put a gold counter on it.
//! Each creature with a gold counter on it is a Wall in addition to its other creature types and
//! has defender. (Those creatures can't attack.)
//! When this enchantment leaves the battlefield, remove all gold counters from all creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::Aurification
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Types(Types::CREATURE)),
            Players::You,
            false,
        ))
        .effect(&add_counters(that_card(), CounterKind::Gold, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                with_counter(CounterKind::Gold),
            ])),
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Wall),
                Modification::AddKeywords(Keywords::DEFENDER),
            ],
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::Counters(
            CounterEffect::RemoveCounters {
                objects: permanents(Filter::Types(Types::CREATURE)),
                kind: Some(CounterKind::Gold),
                count: Amount::AllCounters(&permanents(Filter::Types(Types::CREATURE))),
                up_to: false,
            },
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
