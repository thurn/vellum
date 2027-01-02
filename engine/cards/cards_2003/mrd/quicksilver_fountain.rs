// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver Fountain {3}
//! Artifact
//!
//! At the beginning of each player's upkeep, that player puts a flood counter on target non-Island
//! land they control of their choice. That land is an Island for as long as it has a flood counter
//! on it.
//! At the beginning of each end step, if all lands on the battlefield are Islands, remove all flood
//! counters from them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Objects = permanents(Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::QuicksilverFountain
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(
                &TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Subtype(Subtype::Island)),
                ]))
                .chosen_by_that_player(),
            )
            .effect(&sequence(&[
                player_adds_counters(that_player(), target(), CounterKind::Flood, 1),
                modify(
                    target(),
                    &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
                    Duration::WhileAffectedHas(CounterKind::Flood),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Subtype(Subtype::Island)),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&Effect::Counters(CounterEffect::RemoveCounters {
                objects: LANDS,
                kind: Some(CounterKind::Flood),
                count: Amount::AllCounters(&LANDS),
                up_to: false,
            })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
