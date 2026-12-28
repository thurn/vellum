// Generated from the card store by `just card header`: notes go below the end marker.
//! Turtles in Time {5}{U}{U}
//! Sorcery
//!
//! Return all creatures to their owners' hands. Each player may shuffle their hand and graveyard
//! into their library, then each player who does draws seven cards.
//! Exile Turtles in Time.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each player may shuffle their hand and graveyard into their library, then each player who does
/// draws seven cards."
static SHUFFLE_AND_DRAW: Effect = may(
    that_player(),
    &sequence(&[
        shuffle_into(
            that_player(),
            Objects::CardsIn {
                players: &that_player(),
                zones: &[Zone::Hand, Zone::Graveyard],
            },
        ),
        draw(that_player(), 7),
    ]),
);

pub static CARD: CardDef = Printed::TurtlesInTime
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_hand(permanents(creature())),
        for_each_player(each_player(), &SHUFFLE_AND_DRAW),
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TURTLES: &str = Card::TurtlesInTime;
    const ISLAND: &str = Card::Island;
    const BEARS: &str = Card::GrizzlyBears;
    const THIRD: Player = Player(P2);
    const SEVEN_ISLANDS: &[&str] = &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND];

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("only the players of three who shuffle draw seven")
                .seats(3)
                .hand(P0, &[TURTLES])
                .battlefield(P0, SEVEN_ISLANDS)
                .battlefield(P1, &[BEARS])
                .library(P0, SEVEN_ISLANDS)
                .library(P2, SEVEN_ISLANDS)
                .actions(&[
                    ME.casts(TURTLES),
                    Resolve,
                    ME.yes(),
                    THEM.no(),
                    THIRD.yes(),
                    ME.has_cards(Zone::Hand, 7),
                    THEM.has(Zone::Hand, BEARS, 1),
                    THEM.has_cards(Zone::Hand, 1),
                    THIRD.has_cards(Zone::Hand, 7),
                    ME.has(Zone::Exile, TURTLES, 1),
                ]),
        ];
}
