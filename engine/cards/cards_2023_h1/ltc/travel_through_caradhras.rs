// Generated from the card store by `just card header`: notes go below the end marker.
//! Travel Through Caradhras {5}{G}
//! Sorcery
//!
//! Council's dilemma — Starting with you, each player votes for Redhorn Pass or Mines of Moria. For
//! each Redhorn Pass vote, search your library for a basic land card and put it onto the
//! battlefield tapped. If you search your library this way, shuffle. For each Mines of Moria vote,
//! return a card from your graveyard to your hand.
//! Exile Travel Through Caradhras.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REDHORN_PASS: u8 = 0;
const MINES_OF_MORIA: u8 = 1;

pub static CARD: CardDef = Printed::TravelThroughCaradhras
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::vote(
            &["Redhorn Pass", "Mines of Moria"],
            &sequence(&[
                Effect::for_each_vote(
                    REDHORN_PASS,
                    &search(
                        you(),
                        Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Supertypes(Supertypes::BASIC),
                        ]),
                        Found::OntoBattlefieldTappedWithoutShuffle,
                    ),
                ),
                if_then(
                    Condition::Compare(
                        Amount::Votes(REDHORN_PASS),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &shuffle(you()),
                ),
                Effect::for_each_vote(
                    MINES_OF_MORIA,
                    &sequence(&[
                        choose(
                            you(),
                            cards_in(Zone::Graveyard, &you(), Filter::Any),
                            Prompt::new(Purpose::Choose)
                                .most(1)
                                .places(Place::Hand, Place::None),
                        ),
                        return_to_hand(those()),
                    ]),
                ),
            ]),
        ),
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAVEL: &str = Card::TravelThroughCaradhras;
    const FOREST: &str = Card::Forest;
    const PLAINS: &str = Card::Plains;
    const ISLAND: &str = Card::Island;
    const REDHORN_PASS: u8 = 0;
    const MINES_OF_MORIA: u8 = 1;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Travel Through Caradhras searches once for each Redhorn Pass vote")
            .battlefield(P0, &[FOREST; 6])
            .hand(P0, &[TRAVEL])
            .library(P0, &[PLAINS, ISLAND, ISLAND])
            .actions(&[
                ME.casts(TRAVEL),
                Resolve,
                ME.chooses_number(REDHORN_PASS),
                THEM.chooses_number(REDHORN_PASS),
                ME.picks_up_to(PLAINS),
                ME.picks_up_to(ISLAND),
                ME.tapped(PLAINS, 1),
                ME.tapped(ISLAND, 1),
                ME.has(Zone::Exile, TRAVEL, 1),
            ]),
        Scenario::new("Travel Through Caradhras returns a card for each Mines of Moria vote")
            .battlefield(P0, &[FOREST; 6])
            .hand(P0, &[TRAVEL])
            .graveyard(P0, &[PLAINS, ISLAND])
            .actions(&[
                ME.casts(TRAVEL),
                Resolve,
                ME.chooses_number(MINES_OF_MORIA),
                THEM.chooses_number(MINES_OF_MORIA),
                ME.picks(PLAINS),
                ME.has(Zone::Hand, PLAINS, 1),
                ME.has(Zone::Hand, ISLAND, 1),
                ME.has(Zone::Exile, TRAVEL, 1),
            ]),
    ];
}
