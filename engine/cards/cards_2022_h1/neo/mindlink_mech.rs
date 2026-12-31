// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindlink Mech {2}{U}
//! Artifact — Vehicle, 4/3
//!
//! Flying
//! Whenever this Vehicle becomes crewed for the first time each turn, until end of turn, this
//! Vehicle becomes a copy of target nonlegendary creature that crewed it this turn, except it's
//! 4/3, it's a Vehicle artifact in addition to its other types, and it has flying.
//! Crew 1
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ExceptIx;

pub static CARD: CardDef = Printed::MindlinkMech
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_CREWED)
            .first_time_each_turn()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                    Filter::CrewedOrSaddledThisThisTurn,
                ]),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
        Ability::crew(1),
    ])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(4, 3),
        CopyChange::AddSubtype(Subtype::Vehicle),
        CopyChange::AddCardTypes(Types::ARTIFACT),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mindlink Mech is itself again the turn after copying Llanowar Elves")
                .interaction(&[Card::LlanowarElves])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::MindlinkMech, Card::LlanowarElves])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::activate(P0, Card::MindlinkMech, 1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::LlanowarElves,
                        count: 2,
                    }),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::Upkeep,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::MindlinkMech,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::LlanowarElves,
                        count: 1,
                    }),
                ]),
        ];
}
