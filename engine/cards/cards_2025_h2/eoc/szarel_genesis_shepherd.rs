// Generated from the card store by `just card header`: notes go below the end marker.
//! Szarel, Genesis Shepherd {2}{B}{R}{G}
//! Legendary Creature — Insect Druid, 2/5
//!
//! Flying
//! You may play lands from your graveyard.
//! Whenever you sacrifice another nontoken permanent during your turn, put a number of +1/+1
//! counters equal to Szarel's power on up to one other target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SzarelGenesisShepherd
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::Another(Filter::Not(&Filter::Token)),
                )
            },
        )
        .triggers_while(&Condition::TurnOf(Players::You))
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::Power(Objects::This),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
