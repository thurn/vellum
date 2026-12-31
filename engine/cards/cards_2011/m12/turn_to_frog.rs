// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn to Frog {1}{U}
//! Instant
//!
//! Until end of turn, target creature loses all abilities and becomes a blue Frog with base power
//! and toughness 1/1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurnToFrog
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::SetColors(Colors::BLUE),
                Modification::SetSubtype(Subtype::Frog),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a lord turned to a Frog gives nothing before and after it dies")
                .interaction(&[
                    "Master of the Pearl Trident",
                    "Merfolk of the Pearl Trident",
                    "Llanowar Elves",
                    "Murder",
                ])
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Island", "Island", "Merfolk of the Pearl Trident"])
                .hand(P0, &["Master of the Pearl Trident"])
                .library(P0, &[Card::Island; 10])
                .battlefield(
                    P1,
                    &[
                        "Island",
                        "Island",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Llanowar Elves",
                    ],
                )
                .hand(P1, &["Turn to Frog", "Murder"])
                .library(P1, &[Card::Island; 10])
                .actions(&[
                    Action::cast(P0, "Master of the Pearl Trident"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::cast(P1, "Turn to Frog"),
                    Action::choose(P1, DecisionKind::Target, "Master of the Pearl Trident"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::choose(P0, DecisionKind::Attacker, "Merfolk of the Pearl Trident"),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P1, "Murder"),
                    Action::choose(P1, DecisionKind::Target, "Master of the Pearl Trident"),
                    Action::choose(P1, DecisionKind::Blocker, "Llanowar Elves"),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Turn to Frog"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Murder"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Merfolk of the Pearl Trident",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Llanowar Elves",
                        count: 0,
                    }),
                ]),
        ];
}
