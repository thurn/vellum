// Generated from the card store by `just card header`: notes go below the end marker.
//! Open the Way {X}{G}{G}
//! Sorcery
//!
//! X can't be greater than the number of players in the game.
//! Reveal cards from the top of your library until you reveal X land cards. Put those land cards
//! onto the battlefield tapped and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PLAYERS_IN_THE_GAME: RuleChange =
    RuleChange::spell_x_at_most(&Amount::PlayerCount(Players::EachPlayer));

pub static CARD: CardDef = Printed::OpenTheWay
    .abilities(&[
        Ability::rule_change(&PLAYERS_IN_THE_GAME).on_the_stack(),
        Ability::spell().effect(&Effect::RevealUntilCounted {
            player: you(),
            filter: Filter::Types(Types::LAND),
            count: Amount::X,
            then: &Revealed::new(
                PutTo::Battlefield { tapped: true },
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Open the Way for two puts two lands onto the battlefield tapped")
            .hand(P0, &[Card::OpenTheWay])
            .battlefield(P0, &[Card::Forest; 6])
            .library(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Island,
                    Prop::Vanilla,
                    Card::Swamp,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.casts(Card::OpenTheWay),
                // X of 0, 1 or 2: two players are in the game, though six Forests pay for 4.
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                Resolve,
                ME.tapped(Card::Island, 1),
                ME.tapped(Card::Swamp, 1),
                ME.controls(Card::Plains, 0),
            ]),
        Scenario::new("Open the Way counts all four players of a four-player game")
            .seats(4)
            .hand(P0, &[Card::OpenTheWay])
            .battlefield(P0, &[Card::Forest; 8])
            .library(P0, &[Card::Island; 6])
            .actions(&[
                ME.casts(Card::OpenTheWay),
                ME.deciding(DecisionKind::X, 5),
                ME.x(4),
                Resolve,
                ME.tapped(Card::Island, 4),
                ME.has(Zone::Library, Card::Island, 2),
            ]),
    ];
}
