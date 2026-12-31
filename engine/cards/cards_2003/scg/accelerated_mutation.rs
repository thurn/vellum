// Generated from the card store by `just card header`: notes go below the end marker.
//! Accelerated Mutation {3}{G}{G}
//! Instant
//!
//! Target creature gets +X/+X until end of turn, where X is the greatest mana value among
//! permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcceleratedMutation
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
                &Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Accelerated Mutation counts Ingenuity Engine's mana value until end of turn",
    )
    .interaction(&[
        Card::ArboretumElemental,
        Card::CentaurCourser,
        Card::IngenuityEngine,
    ])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(
        P0,
        &[
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::CentaurCourser,
            Card::IngenuityEngine,
        ],
    )
    .hand(P0, &[Card::AcceleratedMutation])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::ArboretumElemental])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::AcceleratedMutation),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::CentaurCourser,
            token: false,
            power: 10,
            toughness: 10,
        }),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::CentaurCourser,
            token: false,
            power: 3,
            toughness: 3,
        }),
    ])];
}
