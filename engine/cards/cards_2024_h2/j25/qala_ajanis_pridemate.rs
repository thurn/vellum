// Generated from the card store by `just card header`: notes go below the end marker.
//! Qala, Ajani's Pridemate {3}{W}
//! Legendary Creature — Cat Warrior, 3/3
//!
//! Whenever Qala attacks, other attacking creatures you control get +X/+0 until end of turn, where
//! X is the number of counters on Qala.
//! Whenever you gain life, put a +1/+1 counter on Qala.
//! {3}{W}: You gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QalaAjanisPridemate
    .abilities(&[
        whenever_attacks(&Effect::Modify {
            objects: Objects::Other(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Attacking,
            ]))),
            modifications: &[Modification::pt_by(
                &Amount::AllCounters(&Objects::This),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
            duration: Duration::EndOfTurn,
        }),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
