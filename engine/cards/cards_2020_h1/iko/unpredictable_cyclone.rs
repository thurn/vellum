// Generated from the card store by `just card header`: notes go below the end marker.
//! Unpredictable Cyclone {3}{R}{R}
//! Enchantment
//!
//! If a cycling ability of another nonland card would cause you to draw a card, instead exile cards
//! from the top of your library until you exile a card that shares a card type with the cycled
//! card. You may cast that card without paying its mana cost. Then put the exiled cards that
//! weren't cast this way on the bottom of your library in a random order.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnpredictableCyclone
    .abilities(&[
        Ability::replacing(&Replacement::draws_from_cycling_other_nonland(you())).effect(
            &sequence(&[
                Effect::ExileUntil {
                    player: Players::You,
                    matching: ExileMatch::Card {
                        filter: Filter::SharesCardTypeWith(&Objects::TriggeredOn),
                        below: None,
                    },
                    when_found: &Effect::MayCast {
                        player: Players::You,
                        card: Objects::Those,
                        terms: &CastTerms::FREE,
                        free_below: None,
                        copy: false,
                        face: CastFace::Up,
                        within_x: false,
                        any_number: false,
                        instead: None,
                    },
                },
                Effect::PutIntoLibrary {
                    objects: Objects::Those,
                    position: LibraryPosition::BottomRandom,
                },
            ]),
        ),
        Ability::cycling(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("unpredictable cyclone replaces a cycling draw that plagiarize takes")
            .interaction(&["Plagiarize", "Goblin Piker", "Desert Cerodon"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Unpredictable Cyclone",
                ],
            )
            .hand(P0, &["Plagiarize"])
            .library(
                P0,
                &[
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Goblin Piker",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                ],
            )
            .battlefield(P1, &["Mountain"])
            .hand(P1, &["Desert Cerodon"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P1),
                Action::cast(P0, "Plagiarize"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::activate(P1, "Desert Cerodon", 0),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: "Goblin Piker",
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Goblin Piker",
                    count: 1,
                }),
            ]),
        Scenario::new("each draw thought reflection makes of a cycling draw is replaced")
            .interaction(&["Thought Reflection", "Desert Cerodon"])
            .battlefield(
                P0,
                &["Mountain", "Unpredictable Cyclone", "Thought Reflection"],
            )
            .hand(P0, &["Desert Cerodon"])
            .library(
                P0,
                &["Swamp", "Goblin Piker", "Swamp", "Goblin Piker", "Swamp"],
            )
            .at(1, P0, TurnStep::PrecombatMain)
            .actions(&[
                Action::activate(P0, "Desert Cerodon", 0),
                Action::choose(P0, DecisionKind::ChooseObject, "Thought Reflection"),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: "Goblin Piker",
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: "Goblin Piker",
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Goblin Piker",
                    count: 2,
                }),
            ]),
    ];
}
