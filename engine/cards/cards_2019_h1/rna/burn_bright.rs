// Generated from the card store by `just card header`: notes go below the end marker.
//! Burn Bright {2}{R}
//! Instant
//!
//! Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurnBright
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Burn Bright boosts only your creatures")
        .interaction(&[Card::RagingGoblin, Card::ScrybSprites])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::RagingGoblin,
                Card::ScrybSprites,
            ],
        )
        .hand(P0, &[Card::BurnBright])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::GrizzlyBears])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::BurnBright),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: Card::RagingGoblin,
                token: false,
                power: 3,
                toughness: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: Card::ScrybSprites,
                token: false,
                power: 3,
                toughness: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P1,
                card: Card::GrizzlyBears,
                token: false,
                power: 2,
                toughness: 2,
            }),
        ])];
}
