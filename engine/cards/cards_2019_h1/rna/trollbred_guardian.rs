// Generated from the card store by `just card header`: notes go below the end marker.
//! Trollbred Guardian {4}{G}
//! Creature — Troll Frog Warrior, 5/5
//!
//! {2}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
//! Each creature you control with a +1/+1 counter on it has trample.
// End of the generated card header.
// Phase draft be20bdb760f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrollbredGuardian
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&Effect::Adapt(2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
