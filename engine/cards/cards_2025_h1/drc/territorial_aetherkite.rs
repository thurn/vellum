// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Aetherkite {4}{R}{R}
//! Creature — Cat Dragon, 6/5
//!
//! Flying, haste
//! When this creature enters, you get {E}{E} (two energy counters). Then you may pay one or more
//! {E}. When you do, this creature deals that much damage to each other creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerritorialAetherkite
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 2),
            may_pay_positive_counters(you(), CounterKind::Energy),
            reflexive_carrying(if_you_do(), 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::Other(&permanents(creature()))),
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
