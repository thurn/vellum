// Generated from the card store by `just card header`: notes go below the end marker.
//! Railway Brawler {3}{G}{G}
//! Creature — Rhino Warrior, 5/5
//!
//! Reach, trample
//! Whenever another creature you control enters, put X +1/+1 counters on it, where X is its power.
//! Plot {3}{G} (You may pay {3}{G} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RailwayBrawler
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .where_x()
            .effect(&Effect::AddCounters {
                objects: that_card(),
                kind: CounterKind::PlusOne,
                count: Amount::Power(Objects::TriggeredOn),
            }),
        Ability::plot(mana("{3}{G}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
