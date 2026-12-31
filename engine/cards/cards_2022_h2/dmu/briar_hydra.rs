// Generated from the card store by `just card header`: notes go below the end marker.
//! Briar Hydra {5}{G}
//! Creature — Plant Hydra, 6/6
//!
//! Trample
//! Domain — Whenever this creature deals combat damage to a player, put X +1/+1 counters on target
//! creature you control, where X is the number of basic land types among lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BriarHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .domain()
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Briar Hydra's domain counts Bayou's two land types")
                .interaction(&[Card::Bayou])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::BriarHydra, Card::Bayou])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::choose(P0, DecisionKind::Attacker, Card::BriarHydra),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::BriarHydra,
                        token: false,
                        power: 8,
                        toughness: 8,
                    }),
                ]),
        ];
}
