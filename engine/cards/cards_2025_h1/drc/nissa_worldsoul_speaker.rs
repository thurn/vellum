// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Worldsoul Speaker {3}{G}
//! Legendary Creature — Elf Druid, 3/3
//!
//! Landfall — Whenever a land you control enters, you get {E}{E} (two energy counters).
//! You may pay eight {E} rather than pay the mana cost for permanent spells you cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NissaWorldsoulSpeaker
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::rule_change(&RuleChange::pay_counters_instead(
            you(),
            Filter::Types(Types::PERMANENT),
            &[CostPart::PayCounters(CounterKind::Energy, 8)],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
