// Generated from the card store by `just card header`: notes go below the end marker.
//! Murmurs from Beyond {2}{U}
//! Instant — Arcane
//!
//! Reveal the top three cards of your library. An opponent chooses one of them. Put that card into
//! your graveyard and the rest into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::MurmursFromBeyond
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::You, 3)),
        choose(
            Players::EachOpponent,
            REVEALED,
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Graveyard, Place::Hand),
        ),
        put_into_graveyard(those()),
        return_to_hand(REVEALED),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MURMURS: &str = Card::MurmursFromBeyond;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Murmurs from Beyond: the opponent is asked to choose")
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[MURMURS])
            .library(
                P0,
                &[Card::Swamp, Card::Forest, Card::Plains, Card::Mountain],
            )
            .actions(&[ME.casts(MURMURS), ME.passes(), THEM.passes()]),
        Scenario::new("Murmurs from Beyond: the opponent chooses one of the three revealed cards")
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[MURMURS])
            .library(
                P0,
                &[Card::Swamp, Card::Forest, Card::Plains, Card::Mountain],
            )
            .actions(&[
                ME.casts(MURMURS),
                Resolve,
                THEM.picks(Card::Forest),
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
