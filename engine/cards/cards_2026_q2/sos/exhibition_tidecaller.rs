// Generated from the card store by `just card header`: notes go below the end marker.
//! Exhibition Tidecaller {U}
//! Creature — Djinn Wizard, 0/2
//!
//! Opus — Whenever you cast an instant or sorcery spell, target player mills three cards. If five
//! or more mana was spent to cast that spell, that player mills ten cards instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExhibitionTidecaller
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::player())
            .effect(&if_else(
                Condition::Compare(
                    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                    Comparison::AtLeast,
                    Amount::Fixed(5),
                ),
                &mill(target_player(), 10),
                &mill(target_player(), 3),
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Opus")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Exhibition Tidecaller mills ten when Aether Snap is cast")
            .interaction(&[Card::AetherSnap, Card::DarksteelRelic])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::ExhibitionTidecaller,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::AetherSnap])
            .library(P0, &[Card::Island; 20])
            .library(
                P1,
                &[
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::AetherSnap),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::DarksteelRelic),
                    count: 10,
                }),
            ]),
        Scenario::new("Exhibition Tidecaller mills three for a cheap instant")
            .interaction(&[Card::DarksteelRelic, Card::ReachThroughMists])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::ExhibitionTidecaller, Card::Island])
            .hand(P0, &[Card::ReachThroughMists])
            .library(P0, &[Card::Island; 20])
            .library(
                P1,
                &[
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::DarksteelRelic,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::ReachThroughMists),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::DarksteelRelic),
                    count: 3,
                }),
            ]),
    ];
}
