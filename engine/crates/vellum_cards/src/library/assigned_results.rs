//! A player rolls two dice and chooses which result each of two consecutive instructions reads
//! ([CR 608.2d], [CR 706.6]): Reckless Endeavor.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066

use vellum_engine::DecisionKind;
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::{names, props};

const ENDEAVOR: &str = names::RECKLESS_ENDEAVOR;
const GUIDE: &str = names::PIXIE_GUIDE;
const DWARF: &str = names::BRAZEN_DWARF;
const KNIGHT: &str = names::SILVER_KNIGHT;
const MOUNTAIN: &str = names::MOUNTAIN;
const TREASURE: &str = "Treasure Token";
/// A 2/2 and a 3/3.
const SMALL: &str = props::GREEN_CREATURE.card;
const LARGE: &str = props::GREEN_WHITE_CREATURE.card;

const SETUP: Scenario = Scenario::setup()
    .hand(P0, &[ENDEAVOR])
    .battlefield(P0, &[MOUNTAIN; 7]);

/// The lands that pay for the spell, and `creature`.
const fn lands_and(creature: &'static str) -> [&'static str; 8] {
    let mut cards = [MOUNTAIN; 8];
    cards[7] = creature;
    cards
}

const CAST: Action = ME.casts(ENDEAVOR);

/// Chooses the result `n` of the two.
const fn result(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

const ASSIGNED: &[Scenario] = &[
    SETUP
        .titled("two equal results are assigned without a question")
        .rolls(&[2, 2])
        .battlefield(P1, &[SMALL, LARGE])
        .actions(&[
            CAST,
            Resolve,
            THEM.controls(SMALL, 0),
            THEM.controls(LARGE, 1),
            ME.controls(TREASURE, 2),
        ]),
    SETUP
        .titled("with no creatures the other result still makes Treasures")
        .rolls(&[1, 4])
        .actions(&[
            CAST,
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            result(1),
            ME.controls(TREASURE, 4),
        ]),
    SETUP
        .titled("damage that is all prevented leaves the other result alone")
        .interaction(&[KNIGHT])
        .rolls(&[5, 3])
        .battlefield(P1, &[KNIGHT])
        .actions(&[
            CAST,
            Resolve,
            result(5),
            THEM.controls(KNIGHT, 1),
            ME.controls(TREASURE, 3),
        ]),
    SETUP
        .titled("an ignored die is not one of the results to choose from")
        .interaction(&[GUIDE])
        .rolls(&[1, 2, 6])
        .battlefield(P0, &const { lands_and(GUIDE) })
        .battlefield(P1, &[SMALL])
        .actions(&[
            CAST,
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            result(2),
            THEM.controls(SMALL, 0),
            ME.controls(GUIDE, 1),
            ME.controls(TREASURE, 6),
        ]),
    SETUP
        .titled("what triggers on the two dice waits until both results are used")
        .interaction(&[DWARF])
        .rolls(&[1, 2])
        .battlefield(P0, &const { lands_and(DWARF) })
        .actions(&[
            CAST,
            Resolve,
            result(1),
            ME.controls(TREASURE, 2),
            THEM.life(20),
            stack(1),
            Resolve,
            THEM.life(19),
        ]),
    SETUP
        .titled("a second copy assigns results of its own")
        .hand(P0, &[ENDEAVOR, ENDEAVOR])
        .battlefield(P0, &[MOUNTAIN; 14])
        .rolls(&[2, 1, 3, 2])
        .battlefield(P1, &[SMALL, LARGE])
        .actions(&[
            CAST,
            Resolve,
            result(1),
            THEM.controls(SMALL, 1),
            ME.controls(TREASURE, 2),
            CAST,
            Resolve,
            result(2),
            THEM.controls(SMALL, 0),
            THEM.controls(LARGE, 0),
            ME.controls(TREASURE, 5),
        ]),
    SETUP
        .titled("the damage reaches the creatures of every player at once")
        .seats(3)
        .rolls(&[2, 1])
        .battlefield(P0, &const { lands_and(SMALL) })
        .battlefield(P1, &[SMALL])
        .battlefield(P2, &[SMALL, LARGE])
        .actions(&[
            CAST,
            Resolve,
            result(2),
            ME.controls(SMALL, 0),
            Player(P1).controls(SMALL, 0),
            Player(P2).controls(SMALL, 0),
            Player(P2).controls(LARGE, 1),
            ME.controls(TREASURE, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ENDEAVOR, ASSIGNED)];
