// Generated from the card store by `just card header`: notes go below the end marker.
//! Pir's Whim {3}{G}
//! Sorcery
//!
//! For each player, choose friend or foe. Each friend searches their library for a land card, puts
//! it onto the battlefield tapped, then shuffles. Each foe sacrifices an artifact or enchantment of
//! their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FRIENDS: Players = Players::WithNumber(NumberRank::Chose(0));
const FOES: Players = Players::WithNumber(NumberRank::Chose(1));

pub static CARD: CardDef = Printed::PirsWhim
    .abilities(&[Ability::spell().effect(&Effect::collect_options(
        each_player(),
        you(),
        &["friend", "foe"],
        &[
            for_each_player(
                FRIENDS,
                &search(
                    Players::ThatPlayer,
                    Filter::Types(Types::LAND),
                    Found::OntoBattlefieldTapped,
                ),
            ),
            sacrifice_chosen(
                FOES,
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                1,
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WHIM: &str = Card::PirsWhim;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;

    const SETUP: Scenario = Scenario::setup()
        .hand(P0, &[WHIM, FOREST])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, Prop::Artifact])
        .battlefield(P1, &[Prop::Artifact])
        .library(P0, &[FOREST, Prop::Vanilla])
        .library(P1, &[ISLAND, Prop::Vanilla]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("A friend fetches a tapped land and a foe sacrifices an artifact")
            .actions(&[
                ME.casts(WHIM),
                Resolve,
                ME.chooses_number(0),
                ME.chooses_number(1),
                ME.picks_up_to(FOREST),
                ME.controls(FOREST, 5),
                ME.controls(Prop::Artifact, 1),
                THEM.controls(Prop::Artifact, 0),
                THEM.controls(ISLAND, 0),
            ]),
        SETUP
            .titled("Both players as friends each fetch a land")
            .actions(&[
                ME.casts(WHIM),
                Resolve,
                ME.chooses_number(0),
                ME.chooses_number(0),
                ME.picks_up_to(FOREST),
                THEM.picks_up_to(ISLAND),
                ME.controls(FOREST, 5),
                THEM.controls(ISLAND, 1),
                THEM.tapped(ISLAND, 1),
                THEM.controls(Prop::Artifact, 1),
            ]),
        SETUP
            .titled("Both players as foes each sacrifice an artifact")
            .actions(&[
                ME.casts(WHIM),
                Resolve,
                ME.chooses_number(1),
                ME.chooses_number(1),
                ME.controls(Prop::Artifact, 0),
                THEM.controls(Prop::Artifact, 0),
                ME.controls(FOREST, 4),
            ]),
        SETUP
            .titled("A foe chooses whether to sacrifice an artifact or an enchantment")
            .interaction(&[Card::GloriousAnthem])
            .battlefield(P1, &[Prop::Artifact, Card::GloriousAnthem])
            .actions(&[
                ME.casts(WHIM),
                Resolve,
                ME.chooses_number(0),
                ME.chooses_number(1),
                ME.picks_up_to(FOREST),
                THEM.picks(Card::GloriousAnthem),
                THEM.controls(Prop::Artifact, 1),
                THEM.controls(Card::GloriousAnthem, 0),
                ME.controls(Prop::Artifact, 1),
            ]),
    ];
}
