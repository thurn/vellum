// Generated from the card store by `just card header`: notes go below the end marker.
//! Skatewing Spy {3}{U}
//! Creature — Vedalken Rogue Mutant, 2/3
//!
//! {5}{U}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
//! Each creature you control with a +1/+1 counter on it has flying.
// End of the generated card header.
// Phase draft d9d25ecada73: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkatewingSpy
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{U}"))).effect(&Effect::Adapt(2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
