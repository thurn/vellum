// Generated from the card store by `just card header`: notes go below the end marker.
//! Dominion Supervisor {2}{G}
//! Creature — Vorta Doctor, 3/1
//!
//! When this creature enters, put a +1/+1 counter on target creature.
//! Creatures you control with counters on them have trample.
// End of the generated card header.
// Provisional (unread 2f6e5baa36f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DominionSupervisor
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
