// Generated from the card store by `just card header`: notes go below the end marker.
//! Tromell, Seymour's Butler {2}{G}
//! Legendary Creature — Elf Advisor, 2/3
//!
//! Each other nontoken creature you control enters with an additional +1/+1 counter on it.
//! {1}, {T}: Proliferate X times, where X is the number of nontoken creatures you control that
//! entered this turn. (To proliferate, choose any number of permanents and/or players, then give
//! each another counter of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TromellSeymoursButler
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::You),
            ]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&do_times(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::You),
                Filter::EnteredThisTurn,
            ]))),
            &Effect::Proliferate,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
