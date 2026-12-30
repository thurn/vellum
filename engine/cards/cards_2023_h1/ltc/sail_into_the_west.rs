// Generated from the card store by `just card header`: notes go below the end marker.
//! Sail into the West {2}{G}{U}
//! Instant
//!
//! Will of the council — Starting with you, each player votes for return or embark. If return gets
//! more votes, each player returns up to two cards from their graveyard to their hand, then you
//! exile Sail into the West. If embark gets more votes or the vote is tied, each player may discard
//! their hand and draw seven cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RETURN: Amount = Amount::Votes(0);
const EMBARK: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::SailIntoTheWest
    .abilities(&[Ability::spell().effect(&Effect::vote(
        &["return", "embark"],
        &if_else(
            Condition::Compare(RETURN, Comparison::MoreThan, EMBARK),
            &sequence(&[
                for_each_player(
                    each_player(),
                    &sequence(&[
                        Effect::ChooseCards {
                            player: that_player(),
                            among: cards_in(Zone::Graveyard, &that_player(), Filter::Any),
                            count: Amount::Fixed(2),
                            limit: PickLimit::UpTo,
                            prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
                        },
                        return_to_hand(those()),
                    ]),
                ),
                exile(this()),
            ]),
            &for_each_player(
                each_player(),
                &may(
                    that_player(),
                    &sequence(&[
                        discard_cards(hand_of(&that_player())),
                        draw(that_player(), 7),
                    ]),
                ),
            ),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAIL: &str = Card::SailIntoTheWest;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;
    const PLAINS: &str = Card::Plains;
    const RETURN: u8 = 0;
    const EMBARK: u8 = 1;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sail into the West embarks on a tie, and an empty hand draws seven")
            .battlefield(P0, &[FOREST, FOREST, ISLAND, ISLAND])
            .hand(P0, &[SAIL])
            .hand(P1, &[])
            .library(P0, &[PLAINS; 8])
            .library(
                P1,
                &[
                    PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ISLAND,
                ],
            )
            .actions(&[
                ME.casts(SAIL),
                Resolve,
                ME.chooses_number(RETURN),
                THEM.chooses_number(EMBARK),
                ME.no(),
                THEM.yes(),
                ME.has_cards(Zone::Hand, 0),
                THEM.has(Zone::Hand, PLAINS, 7),
                ME.has(Zone::Graveyard, SAIL, 1),
            ]),
        Scenario::new("Sail into the West lets each of three players return two cards")
            .seats(3)
            .battlefield(P0, &[FOREST, FOREST, ISLAND, ISLAND])
            .hand(P0, &[SAIL])
            .graveyard(P0, &[PLAINS, PLAINS])
            .graveyard(P1, &[FOREST])
            .graveyard(P2, &[ISLAND, ISLAND])
            .actions(&[
                ME.casts(SAIL),
                Resolve,
                ME.chooses_number(RETURN),
                THEM.chooses_number(RETURN),
                Player(P2).chooses_number(EMBARK),
                ME.picks_up_to(PLAINS),
                ME.picks_up_to(PLAINS),
                THEM.picks_up_to(FOREST),
                Player(P2).picks_up_to(ISLAND),
                Player(P2).picks_up_to(ISLAND),
                ME.has(Zone::Hand, PLAINS, 2),
                THEM.has(Zone::Hand, FOREST, 1),
                Player(P2).has(Zone::Hand, ISLAND, 2),
                ME.has(Zone::Exile, SAIL, 1),
            ]),
    ];
}
