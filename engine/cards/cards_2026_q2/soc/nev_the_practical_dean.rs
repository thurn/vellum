// Generated from the card store by `just card header`: notes go below the end marker.
//! Nev, the Practical Dean {2}{G}
//! Legendary Creature — Merfolk Wizard, 2/2
//!
//! Creatures you control with counters on them have trample.
//! Whenever you cast your first spell with {X} in its mana cost each turn, put X +1/+1 counters on
//! Nev.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NevThePracticalDean
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::ManaCostHasX)
                .numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::TriggeringX,
        }),
    ])
    .card();
