// Generated from the card store by `just card header`: notes go below the end marker.
//! Volt Charge {2}{R}
//! Instant
//!
//! Volt Charge deals 3 damage to any target. Proliferate. (Choose any number of permanents and/or
//! players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoltCharge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            Effect::Proliferate,
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Volt Charge proliferates the loyalty counters of Chandra, Pyromaster")
                .interaction(&[Card::ChandraPyromaster])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::ChandraPyromaster,
                    ],
                )
                .hand(P0, &[Card::VoltCharge])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::VoltCharge),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::choose(P0, DecisionKind::ChooseUpTo, Card::ChandraPyromaster),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 17,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::VoltCharge),
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::ChandraPyromaster,
                        kind: CounterKind::Loyalty,
                        count: 5,
                    }),
                ]),
        ];
}
