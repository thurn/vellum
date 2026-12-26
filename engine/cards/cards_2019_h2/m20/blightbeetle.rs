// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightbeetle {1}{B}
//! Creature — Insect, 1/1
//!
//! Protection from green (This creature can't be blocked, targeted, dealt damage, enchanted, or
//! equipped by anything green.)
//! Creatures your opponents control can't have +1/+1 counters put on them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blightbeetle
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::GREEN,
            ))],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                rule: PermanentRule::CantGetCounters(CounterKind::PlusOne),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
