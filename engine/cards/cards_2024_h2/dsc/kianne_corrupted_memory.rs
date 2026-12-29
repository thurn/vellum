// Generated from the card store by `just card header`: notes go below the end marker.
//! Kianne, Corrupted Memory {2}{G}{U}
//! Legendary Creature — Illusion, 2/2
//!
//! As long as Kianne's power is even, you may cast noncreature spells as though they had flash.
//! As long as Kianne's power is odd, you may cast creature spells as though they had flash.
//! Whenever you draw a card, put a +1/+1 counter on Kianne.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KianneCorruptedMemory
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Not(&Filter::Types(Types::CREATURE))),
            when: When::AsInstant,
        })
        .only_if(&Condition::Is(
            Objects::This,
            Filter::stat(Stat::Power, Comparison::Equal, StatValue::Even),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
            when: When::AsInstant,
        })
        .only_if(&Condition::Is(
            Objects::This,
            Filter::stat(Stat::Power, Comparison::Equal, StatValue::Odd),
        )),
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
