//! Fateseal ([CR 701.29](https://yawgatog.com/resources/magic-rules/#R70129)).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, Ending, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

/// "Put target creature on top of its owner's library, then fateseal 2."
const SPIN: &str = names::SPIN_INTO_MYTH;
/// A 2/2 creature.
const BEARS: &str = props::GREEN_CREATURE.card;

const JACE: &str = names::JACE_THE_MIND_SCULPTOR;

/// With no card on top of the library there is none to look at and nothing to ask
/// ([CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)): "If an effect attempts to
/// do something impossible, it does only as much as possible." The ability resolves with no
/// question, and the player whose library is empty loses at their next draw
/// ([CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b)).
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Looking at the top card of an empty library asks nothing")
            .permanents(P0, &[Permanent::new(JACE)])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .library(P1, &[])
            .actions(&[
                Action::activate(P0, JACE, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::assert(Assertion::Outcome {
                    outcome: Ending::Win { player: P0 },
                }),
            ]),
    ];

/// A player can put the looked-at card on the bottom or leave it in place.
pub const TOP_OR_BOTTOM: &[Scenario] =
    &[
        Scenario::new("+2 puts the top of an opponent's library on the bottom")
            .battlefield(P0, &[JACE])
            .library(P0, &[names::ISLAND, names::PLAINS])
            .library(P1, &[props::ARTIFACT.card, names::PLAINS, names::ISLAND])
            .actions(&[
                ME.activates(JACE, 0), // +2
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                // Assertions read the next open decision: by then, the opponent has drawn the
                // Plains that the artifact left on top.
                THEM.library_top(&[names::ISLAND, props::ARTIFACT.card]),
                THEM.has(Zone::Hand, names::PLAINS, 1),
                ME.has_loyalty(JACE, 5),
                // The next turn, Jace looks at his own top card and keeps it there.
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(JACE, 0),
                ME.targets_player(ME),
                ME.no(),
                ME.library_top(&[names::PLAINS]),
                ME.has_loyalty(JACE, 7),
            ]),
    ];

/// To fateseal 2, a player looks at the top two cards of an opponent's library, then puts any
/// number of them on the bottom and the rest on top, in any order
/// ([CR 701.29a](https://yawgatog.com/resources/magic-rules/#R70129a)): "put any number of them on
/// the bottom of that library in any order and the rest on top of that library in any order." The
/// creature that Spin into Myth puts on top of its owner's library is one of the two.
pub const TWO_CARDS: &[Scenario] = &[
    SPUN.titled("Fateseal 2 puts one card on the bottom and leaves the other on top")
        .actions(&[
            ME.casts(SPIN),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.done_picking(),
            THEM.library_top(&[names::PLAINS, names::SWAMP, names::FOREST, BEARS]),
        ]),
    SPUN.titled("Fateseal 2 puts both cards on the bottom in the order chosen")
        .actions(&[
            ME.casts(SPIN),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            ME.picks_up_to(BEARS),
            THEM.library_top(&[names::SWAMP, names::FOREST, names::PLAINS, BEARS]),
        ]),
    SPUN.titled("Fateseal 2 leaves both cards on top in the order chosen")
        .actions(&[
            ME.casts(SPIN),
            Resolve,
            ME.done_picking(),
            ME.picks(names::PLAINS),
            THEM.library_top(&[names::PLAINS, BEARS, names::SWAMP, names::FOREST]),
        ]),
    // The creature is the caster's own, so it goes to the caster's library, and the fateseal still
    // looks at the opponent's.
    SPUN.titled("Fateseal 2 looks at an opponent's library, whoever owned the creature")
        .battlefield(P1, &[])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                BEARS,
            ],
        )
        .actions(&[
            ME.casts(SPIN),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            ME.done_picking(),
            ME.library_top(&[BEARS, names::ISLAND]),
            THEM.library_top(&[names::SWAMP, names::FOREST, names::PLAINS]),
        ]),
];

/// Spin into Myth in hand with the mana for it, and an opponent with one creature to target. A land
/// to play keeps the caster in their main phase after the spell, before the opponent's next draw.
const SPUN: Scenario = Scenario::new("spin into myth")
    .battlefield(P0, &[names::ISLAND; 5])
    .hand(P0, &[SPIN, names::PLAINS])
    .library(P0, &[names::ISLAND])
    .battlefield(P1, &[BEARS])
    .library(P1, &[names::PLAINS, names::SWAMP, names::FOREST]);

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::JACE_THE_MIND_SCULPTOR, TOP_OR_BOTTOM),
    (names::JACE_THE_MIND_SCULPTOR, SCENARIOS),
    (SPIN, TWO_CARDS),
];
