// Generated from the card store by `just card header`: notes go below the end marker.
//! Shelldock Isle
//! Land
//!
//! Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face
//! down, then put the rest on the bottom in a random order.)
//! This land enters tapped.
//! {T}: Add {U}.
//! {U}, {T}: You may play the exiled card without paying its mana cost if a library has twenty or
//! fewer cards in it.
// End of the generated card header.

use crate::prelude::*;

/// "The number of cards in your library", read for each player in their place.
const LIBRARY_SIZE: Amount = Amount::Count(&library_of(&Players::You));

/// "A library has twenty or fewer cards in it": whichever library is smallest.
const A_LIBRARY_HAS_TWENTY_OR_FEWER: Condition = Condition::Compare(
    Amount::Fewest(Players::EachPlayer, &LIBRARY_SIZE),
    Comparison::AtMost,
    Amount::Fixed(20),
);

pub static CARD: CardDef = Printed::ShelldockIsle
    .abilities(&[
        Ability::hideaway(4),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP])).effect(&if_then(
            A_LIBRARY_HAS_TWENTY_OR_FEWER,
            &may_play_free(you(), Objects::ExiledWithThis),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ISLE: &str = Card::ShelldockIsle;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shelldock Isle plays its card when an opponent's library is small")
            .interaction(&["Ulamog's Crusher"])
            .seed(0)
            .battlefield(P0, &["Island"])
            .hand(P0, &["Shelldock Isle"])
            .library(
                P0,
                &[
                    "Ulamog's Crusher",
                    "Ulamog's Crusher",
                    "Ulamog's Crusher",
                    "Ulamog's Crusher",
                ],
            )
            .library(
                P1,
                &[
                    "Bronze Sable",
                    "Bronze Sable",
                    "Bronze Sable",
                    "Bronze Sable",
                ],
            )
            .actions(&[
                Action::PlayLand {
                    player: P0,
                    card: "Shelldock Isle",
                },
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, "Shelldock Isle", 3),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: "Ulamog's Crusher",
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Shelldock Isle",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Library,
                    card: None,
                    count: 3,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Island",
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Island",
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Ulamog's Crusher",
                    count: 1,
                }),
            ]),
        // Hideaway 4 looks at four cards: the fifth is the library's top afterwards.
        Scenario::new("Hideaway looks at the top four cards and leaves the fifth on top")
            .hand(P0, &[ISLE])
            .library(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.plays(ISLE),
                Resolve,
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.library_top(&[Card::Island]),
            ]),
        // A land hidden away is played, not cast, and uses the turn's land play.
        Scenario::new("The hidden land is played during its controller's turn")
            .hand(P0, &[ISLE])
            .battlefield(P0, &[Card::Island])
            .library(
                P0,
                &[
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P1, &[Card::Plains; 22])
            .actions(&[
                ME.plays(ISLE),
                Resolve,
                ME.picks(Card::Island),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(ISLE, 3),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::Island),
                ME.controls(Card::Island, 2),
                ME.has(Zone::Exile, Card::Island, 0),
            ]),
        Scenario::new("Shelldock Isle can play a card when only the opponent has twenty cards")
            .hand(P0, &[ISLE])
            .battlefield(P0, &[Card::Island])
            .library(P0, &[Card::Plains; 23])
            .library(P1, &[Card::Plains; 21])
            .actions(&[
                ME.plays(ISLE),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Library, 21),
                THEM.has_cards(Zone::Library, 20),
                ME.activates(ISLE, 3),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::Plains),
                ME.controls(Card::Plains, 1),
            ]),
        // With twenty-one cards in every library as the ability resolves, it does nothing:
        // hideaway and a draw take two from the first player's twenty-three.
        Scenario::new("With more than twenty cards in every library nothing is played")
            .hand(P0, &[ISLE])
            .battlefield(P0, &[Card::Island])
            .library(P0, &[Card::Plains; 23])
            .library(P1, &[Card::Plains; 22])
            .actions(&[
                ME.plays(ISLE),
                // Four alike Plains ask nothing.
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(ISLE, 3),
                Resolve,
                ME.has(Zone::Exile, Card::Plains, 1),
                ME.controls(Card::Plains, 0),
            ]),
    ];
}
