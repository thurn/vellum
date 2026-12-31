// Generated from the card store by `just card header`: notes go below the end marker.
//! No Rest for the Wicked {1}{B}
//! Enchantment
//!
//! Sacrifice this enchantment: Return to your hand all creature cards in your graveyard that were
//! put there from the battlefield this turn.
// End of the generated card header.
// Provisional (unread 1024e523953f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoRestForTheWicked
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&return_to_hand(
            cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::PutIntoGraveyardThisTurn {
                        from: Some(Zone::Battlefield),
                    },
                ]),
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("No Rest for the Wicked leaves a borrowed Memnite with its owner")
                .interaction(&[Card::BeaconOfUnrest, Card::MoorlandInquisitor])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::MoorlandInquisitor,
                    ],
                )
                .hand(P0, &[Card::NoRestForTheWicked, Card::BeaconOfUnrest])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::MoorlandInquisitor, "Memnite"])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, Card::NoRestForTheWicked),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::choose(P1, DecisionKind::Attacker, "Memnite"),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Blocker, Card::MoorlandInquisitor),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::BeaconOfUnrest),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, "Memnite"),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::choose(P1, DecisionKind::Blocker, Card::MoorlandInquisitor),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, Card::NoRestForTheWicked, 0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 7,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Memnite"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Memnite"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::NoRestForTheWicked,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::NoRestForTheWicked),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Memnite"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: Some("Memnite"),
                        count: 0,
                    }),
                ]),
        ];
}
