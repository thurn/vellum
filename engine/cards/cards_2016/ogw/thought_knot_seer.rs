// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought-Knot Seer {3}{C}
//! Creature — Eldrazi, 4/4
//!
//! ({C} represents colorless mana.)
//! When this creature enters, target opponent reveals their hand. You choose a nonland card from it
//! and exile that card.
//! When this creature leaves the battlefield, target opponent draws a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtKnotSeer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
            ])),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::opponent())
            .effect(&draw(target_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEER: &str = Card::ThoughtKnotSeer;

    const fn casting(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[Card::AncientTomb])
            .battlefield(P0, &[Card::AncientTomb, Card::AncientTomb])
            .hand(P0, &[SEER])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Four colored mana cannot pay for the Seer")
            .battlefield(P0, &[Card::Island; 4])
            .hand(P0, &[SEER, Card::Island])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        casting("Thought-Knot Seer exiles the chosen nonland card")
            .hand(P1, &[Card::Island, Prop::Artifact, Prop::Vanilla])
            .library(P1, &[Card::Mountain; 2])
            .actions(&[
                ME.casts(SEER),
                Resolve,
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Prop::Vanilla),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                THEM.has(Zone::Hand, Card::Island, 1),
                THEM.has(Zone::Hand, Prop::Artifact, 1),
            ]),
        casting("A Thought-Knot Seer destroyed in response can exile the card just drawn")
            .interaction(&[Card::AncientTomb, Card::GetLost])
            .battlefield(P1, &[Card::Plains; 2])
            .hand(P1, &[Card::GetLost, Card::Island, Prop::Vanilla])
            .library(P1, &[Prop::Artifact, Card::Plains])
            .actions(&[
                ME.casts(SEER),
                Resolve,
                stack(1),
                ME.passes(),
                THEM.casts(Card::GetLost),
                stack(2),
                Resolve,
                ME.has(Zone::Graveyard, SEER, 1),
                Resolve,
                ME.picks(Prop::Artifact),
                THEM.has(Zone::Exile, Prop::Artifact, 1),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        Scenario::new("Returning Thought-Knot Seer to hand gives the opponent a card")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SEER])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .library(P1, &[Prop::Vanilla, Card::Island])
            .actions(&[
                THEM.casts(Prop::Removal),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, SEER, 1),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        Scenario::new("Exiling Thought-Knot Seer gives the opponent a card")
            .interaction(&[Card::Solitude])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SEER])
            .battlefield(P1, &[Card::Plains; 5])
            .hand(P1, &[Card::Solitude])
            .library(P1, &[Prop::Vanilla, Card::Island])
            .actions(&[
                THEM.casts(Card::Solitude),
                Resolve,
                THEM.target_count(1),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, SEER, 1),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        Scenario::new("Reflector Mage bouncing Thought-Knot Seer draws its opponent a card")
            .interaction(&[Card::ReflectorMage])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Island, Card::Island],
            )
            .hand(P0, &[Card::ReflectorMage])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::ThoughtKnotSeer,
                    Card::Wastes,
                    Card::Wastes,
                    Card::Wastes,
                    Card::Wastes,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::ReflectorMage),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ReflectorMage,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some("Thought-Knot Seer"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
        Scenario::new("Unsummon on Thought-Knot Seer draws its opponent a card")
            .interaction(&[Card::Unsummon])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::Island])
            .hand(P0, &[Card::Unsummon])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::ThoughtKnotSeer,
                    Card::Wastes,
                    Card::Wastes,
                    Card::Wastes,
                    Card::Wastes,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Unsummon),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Unsummon"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some("Thought-Knot Seer"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
        Scenario::new("destroying Thought-Knot Seer draws its opponent a card")
            .interaction(&[Card::DoomBlade])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::DoomBlade])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::ThoughtKnotSeer,
                    Card::Wastes,
                    Card::Wastes,
                    Card::Wastes,
                    Card::Wastes,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::DoomBlade),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Thought-Knot Seer"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
    ];
}
