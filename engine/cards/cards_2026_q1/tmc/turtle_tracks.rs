// Generated from the card store by `just card header`: notes go below the end marker.
//! Turtle Tracks {2}{G}
//! Sorcery
//!
//! Any number of target players may each search their library for a basic land card, put it onto
//! the battlefield under their control, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::TurtleTracks
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any))
        .effect(&for_each_player(
            target_player(),
            &may(
                that_player(),
                &search(that_player(), BASIC_LAND, Found::OntoBattlefield),
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRACKS: &str = Card::TurtleTracks;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;
    const MOUNTAIN: &str = Card::Mountain;
    const PLAINS: &str = Card::Plains;
    const THIRD: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("targeted players choose before any land enters, then lands enter together")
            .seats(3)
            // The extra land in hand keeps priority on P0 after resolution.
            .hand(P0, &[TRACKS, FOREST])
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .library(P0, &[PLAINS])
            .library(P1, &[MOUNTAIN])
            .library(P2, &[ISLAND])
            .actions(&[
                ME.casts(TRACKS),
                ME.target_count(3),
                ME.targets_player(ME),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                ME.picks_up_to(PLAINS),
                // No land enters while later players are still choosing.
                ME.controls(PLAINS, 0),
                THEM.yes(),
                THEM.picks_up_to(MOUNTAIN),
                ME.controls(PLAINS, 0),
                THEM.controls(MOUNTAIN, 0),
                THIRD.yes(),
                ME.controls(PLAINS, 0),
                THEM.controls(MOUNTAIN, 0),
                THIRD.picks_up_to(ISLAND),
                ME.controls(PLAINS, 1),
                THEM.controls(MOUNTAIN, 1),
                THIRD.controls(ISLAND, 1),
            ]),
        Scenario::new("only the chosen players of three search")
            .seats(3)
            .hand(P0, &[TRACKS])
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[MOUNTAIN])
            .library(P2, &[MOUNTAIN])
            .actions(&[
                ME.casts(TRACKS),
                ME.target_count(1),
                ME.targets_player(THIRD),
                Resolve,
                THIRD.yes(),
                THIRD.picks_up_to(MOUNTAIN),
                THIRD.controls(MOUNTAIN, 1),
                THEM.controls(MOUNTAIN, 0),
            ]),
        Scenario::new("with no player chosen nobody searches")
            .hand(P0, &[TRACKS])
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[MOUNTAIN])
            .actions(&[
                ME.casts(TRACKS),
                ME.target_count(0),
                Resolve,
                ME.has(Zone::Graveyard, TRACKS, 1),
                THEM.controls(MOUNTAIN, 0),
            ]),
        Scenario::new("a chosen player may search an empty library")
            .hand(P0, &[TRACKS])
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[])
            .actions(&[
                ME.casts(TRACKS),
                ME.target_count(1),
                ME.targets_player(THEM),
                Resolve,
                THEM.yes(),
                ME.has(Zone::Graveyard, TRACKS, 1),
            ]),
    ];
}
