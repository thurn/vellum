// Generated from the card store by `just card header`: notes go below the end marker.
//! Shai-Hulud {6}{G}{G}{G}
//! Creature — Wurm, 12/12
//!
//! Trample, indestructible
//! When this creature enters, destroy all artifacts and enchantments. For each player who
//! controlled a permanent destroyed this way, search your library for a basic land card or a Desert
//! card. Put those cards onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PLAYERS_WHO_LOST_ONE: Amount = Amount::PlayersWho(
    Players::EachPlayer,
    &Condition::AnyWasControlledBy(Objects::Those, &Players::You),
);

static SEARCH: Effect = Effect::Search {
    player: you(),
    filter: Filter::AnyOf(&[
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Filter::Subtype(Subtype::Desert),
    ]),
    count: PLAYERS_WHO_LOST_ONE,
    found: Found::OntoBattlefieldTapped,
};

pub static CARD: CardDef = Printed::ShaiHulud
    .keywords(Keywords::INDESTRUCTIBLE.union(Keywords::TRAMPLE))
    .abilities(&[when_enters(&sequence(&[
        destroy(permanents(Filter::Types(
            Types::ARTIFACT.union(Types::ENCHANTMENT),
        ))),
        // "For each player who controlled a permanent destroyed this way": with none there is
        // no search and no shuffle.
        if_then(
            Condition::AnyWasControlledBy(Objects::Those, &Players::EachPlayer),
            &SEARCH,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAI: &str = Card::ShaiHulud;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("with nothing destroyed, the library is neither searched nor shuffled")
                .hand(P0, &[SHAI])
                .battlefield(P0, &[Card::Forest; 9])
                .library(
                    P0,
                    &[
                        Card::Island,
                        Card::Swamp,
                        Card::Mountain,
                        Card::Plains,
                        Card::Forest,
                    ],
                )
                .actions(&[
                    ME.casts(SHAI),
                    Resolve,
                    Resolve,
                    ME.library_top(&[
                        Card::Island,
                        Card::Swamp,
                        Card::Mountain,
                        Card::Plains,
                        Card::Forest,
                    ]),
                ]),
        ];
}
