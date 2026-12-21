// Generated from the card store by `just card header`: notes go below the end marker.
//! Temperamental Oozewagg {3}{G}
//! Creature — Ooze Brushwagg, 4/4
//!
//! {2}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
//! Modified creatures you control have trample. (Equipment, Auras you control, and counters are
//! modifications.)
// End of the generated card header.
// Phase draft 77ca6f7e32ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemperamentalOozewagg
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&Effect::Adapt(2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
