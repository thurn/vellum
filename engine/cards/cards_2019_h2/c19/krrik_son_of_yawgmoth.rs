// Generated from the card store by `just card header`: notes go below the end marker.
//! K'rrik, Son of Yawgmoth {4}{B/P}{B/P}{B/P}
//! Legendary Creature — Phyrexian Horror Minion, 2/2
//!
//! ({B/P} can be paid with either {B} or 2 life.)
//! Lifelink
//! For each {B} in a cost, you may pay 2 life rather than pay that mana.
//! Whenever you cast a black spell, put a +1/+1 counter on K'rrik.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrrikSonOfYawgmoth
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LifeForMana(ManaColor::Black),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK)))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
