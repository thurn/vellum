// Generated from the card store by `just card header`: notes go below the end marker.
//! Become Immense {5}{G}
//! Instant
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Target creature gets +6/+6 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BecomeImmense
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(6, 6)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("A pumped Inkmoth Nexus poisons with infect")
            .interaction(&["Inkmoth Nexus"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Forest",
                    "Forest",
                    "Forest",
                    "Forest",
                    "Forest",
                    "Forest",
                    "Forest",
                    "Inkmoth Nexus",
                ],
            )
            .hand(P0, &["Become Immense"])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, "Inkmoth Nexus", 1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, "Inkmoth Nexus"),
                Action::cast(P0, "Become Immense"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Inkmoth Nexus",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Become Immense"),
                    count: 1,
                }),
                Action::assert(Assertion::PlayerCounters {
                    player: P1,
                    kind: CounterKind::Poison,
                    count: 7,
                }),
            ])];
}
