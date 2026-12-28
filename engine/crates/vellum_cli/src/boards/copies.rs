//! Boards on which a spell is copied for players as well as permanents.

use vellum_card_names::names::{
    GRIZZLY_BEARS, LIGHTNING_BOLT, LLANOWAR_ELVES, MOTHER_OF_RUNES, MOUNTAIN, RADIATE,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};

use super::shorthand::LANDS;

pub(super) const COPIES: &[Scenario] = &[
    // The opponent casts Lightning Bolt at the human, who copies it with Radiate and orders the
    // copies for the opponent and three creatures.
    Scenario::new("choice-copy-player-order")
        .at(4, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                LLANOWAR_ELVES,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[RADIATE])
        .library(P0, LANDS)
        .battlefield(P1, &[MOTHER_OF_RUNES, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P1, LIGHTNING_BOLT),
            Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
            Action::cast(P0, RADIATE),
            Action::Resolve,
        ]),
];
