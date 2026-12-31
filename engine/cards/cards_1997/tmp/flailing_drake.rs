// Generated from the card store by `just card header`: notes go below the end marker.
//! Flailing Drake {3}{G}
//! Creature — Drake, 2/3
//!
//! Flying
//! Whenever this creature blocks or becomes blocked by a creature, that creature gets +1/+1 until
//! end of turn.
// End of the generated card header.
// Provisional (unread 9132b315e809, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlailingDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        Objects::TriggeredOn,
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Flailing Drake gives the Snapping Drake that blocks it +1/+1")
                .interaction(&[Card::SnappingDrake])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::FlailingDrake,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        "Snapping Drake",
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, Card::FlailingDrake),
                    Action::choose(P1, DecisionKind::Blocker, "Snapping Drake"),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::FlailingDrake),
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: "Snapping Drake",
                        token: false,
                        power: 4,
                        toughness: 3,
                    }),
                ]),
        ];
}
