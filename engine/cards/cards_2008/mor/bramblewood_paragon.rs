// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramblewood Paragon {1}{G}
//! Creature — Elf Warrior, 2/2
//!
//! Each other Warrior creature you control enters with an additional +1/+1 counter on it.
//! Each creature you control with a +1/+1 counter on it has trample.
// End of the generated card header.
// Provisional (unread a881f8e078dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BramblewoodParagon
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Warrior),
                Filter::Whose(&Players::You),
            ]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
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
