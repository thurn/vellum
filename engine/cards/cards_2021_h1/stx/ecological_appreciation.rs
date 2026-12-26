// Generated from the card store by `just card header`: notes go below the end marker.
//! Ecological Appreciation {X}{2}{G}
//! Sorcery
//!
//! Search your library and graveyard for up to four creature cards with different names that each
//! have mana value X or less and reveal them. An opponent chooses two of those cards. Shuffle the
//! chosen cards into your library and put the rest onto the battlefield. Exile Ecological
//! Appreciation.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EcologicalAppreciation
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
            count: Amount::Fixed(4),
            found: Found::DifferentNamesOpponentShuffle { to_library: 2 },
            either: false,
        },
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ECO: &str = Card::EcologicalAppreciation;
    const BEARS: &str = Card::GrizzlyBears;
    const ELVES: &str = Card::LlanowarElves;
    const MYSTIC: &str = Card::ElvishMystic;
    const LIONS: &str = Card::SavannahLions;
    /// X = 2.
    const BASE: Scenario = Scenario::setup().hand(P0, &[ECO]).battlefield(
        P0,
        &[
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
        ],
    );

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Ecological Appreciation: the opponent shuffles two of four back")
            .interaction(&[ELVES, MYSTIC, LIONS])
            .library(P0, &[ELVES, BEARS, ELVES, Card::SerraAngel])
            .graveyard(P0, &[MYSTIC, LIONS])
            .actions(&[
                ME.casts(ECO),
                ME.x(2),
                Resolve,
                ME.picks_up_to(ELVES),
                ME.picks_up_to(BEARS),
                ME.picks_up_to(MYSTIC),
                ME.picks_up_to(LIONS),
                THEM.picks(ELVES),
                THEM.picks(MYSTIC),
                ME.controls(BEARS, 1),
                ME.controls(LIONS, 1),
                ME.controls(ELVES, 0),
                ME.controls(MYSTIC, 0),
                ME.has(Zone::Library, ELVES, 2),
                ME.has(Zone::Library, MYSTIC, 1),
                ME.has(Zone::Exile, ECO, 1),
            ]),
        BASE.titled("Ecological Appreciation: two cards found are both shuffled in")
            .interaction(&[MYSTIC])
            .library(P0, &[BEARS, Card::Island])
            .graveyard(P0, &[MYSTIC])
            .actions(&[
                ME.casts(ECO),
                ME.x(2),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(MYSTIC),
                ME.controls(BEARS, 0),
                ME.controls(MYSTIC, 0),
                ME.has(Zone::Library, BEARS, 1),
                ME.has(Zone::Library, MYSTIC, 1),
                ME.has(Zone::Exile, ECO, 1),
            ]),
    ];
}
