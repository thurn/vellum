//! Boards on which a spell is copied for players as well as permanents.

use vellum_card_names::names::{
    DOUBLE_VISION, GRIZZLY_BEARS, IRAXXA_EMPRESS_OF_MARS, ISLAND, LIGHTNING_BOLT, LLANOWAR_ELVES,
    MOTHER_OF_RUNES, MOUNTAIN, ORNITHOPTER, PLAINS, RADIATE, WRENNS_RESOLVE,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};

use super::shorthand::LANDS;

pub(super) const COPIES: &[Scenario] = &[
    // Only the cast from exile triggers Iraxxa. Double Vision copies the hand spell
    // without casting the copy. Both players can respond while the trigger is on top.
    Scenario::new("paradox")
        .at(4, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                IRAXXA_EMPRESS_OF_MARS,
                DOUBLE_VISION,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[WRENNS_RESOLVE, LIGHTNING_BOLT])
        .library(P0, &[ORNITHOPTER, ISLAND, PLAINS, MOUNTAIN, ISLAND, PLAINS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, WRENNS_RESOLVE),
            Action::Resolve,
            Action::cast(P0, ORNITHOPTER),
        ]),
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
