// Generated from the card store by `just card header`: notes go below the end marker.
//! Double Vision {3}{R}{R}
//! Enchantment
//!
//! Whenever you cast your first instant or sorcery spell each turn, copy that spell. You may choose
//! new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoubleVision
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, instant_or_sorcery())
            .numbered(CastNumber::ByCasterMatching(1)),
    )
    .effect(&copy_spell(Objects::TriggeredOn))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Double Vision copies the first instant of the turn")
                .interaction(&[Card::Shock])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::DoubleVision, Card::Mountain])
                .hand(P0, &[Card::Shock])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Shock),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 16,
                    }),
                ]),
        ];
}
