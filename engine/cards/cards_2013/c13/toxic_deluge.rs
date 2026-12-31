// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxic Deluge {2}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, pay X life.
//! All creatures get -X/-X until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToxicDeluge
    .additional_cost(&[CostPart::LifeX])
    .abilities(&[Ability::spell().effect(&modify(
        permanents(creature()),
        &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Toxic Deluge's life payment sets how much Serra Angel shrinks")
                .interaction(&[Card::SerraAngel])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Swamp"; 5])
                .hand(P0, &["Toxic Deluge"])
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Serra Angel"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Toxic Deluge"),
                    Action::answer(P0, DecisionKind::X, Pick::Number { n: 4 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 16,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Serra Angel"),
                        count: 1,
                    }),
                ]),
        ];
}
