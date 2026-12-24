// Generated from the card store by `just card header`: notes go below the end marker.
//! Hagra Constrictor {2}{B}
//! Creature — Snake, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! Each creature you control with a +1/+1 counter on it has menace. (A creature with menace can't
//! be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft 2018b9bf3947: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HagraConstrictor
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
    ])
    .card();
