//! Die results and loyalty changes kept through resolution ([CR 603.12], [CR 606.3],
//! [CR 608.2c], [CR 706.1]): Comet, Stellar Pup, Maddening Hex, Minsc & Boo, Timeless Heroes,
//! and Velukan Dragon.
//!
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
//! [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
//! [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
//! [CR 706.1]: https://yawgatog.com/resources/magic-rules/#R7061

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const COMET: &str = names::COMET_STELLAR_PUP;
const HEX: &str = names::MADDENING_HEX;
const MINSC: &str = names::MINSC_BOO_TIMELESS_HEROES;
const DRAGON: &str = names::VELUKAN_DRAGON;
const BEAR: &str = props::VANILLA.card;
const SHOCK: &str = names::SHOCK;

pub const COMET_SCENARIOS: &[Scenario] = &[
    Scenario::new("Comet rolling double six grants four additional activations this turn")
        .battlefield(P0, &[COMET])
        .rolls(&[6, 6, 1])
        .actions(&[
            ME.activates(COMET, 0),
            Resolve,
            ME.has_loyalty(COMET, 6),
            ME.activates(COMET, 0),
            Resolve,
            ME.has_loyalty(COMET, 7),
            ME.activates(COMET, 0),
            Resolve,
            ME.has_loyalty(COMET, 9),
            ME.controls("Squirrel Token", 2),
        ]),
    Scenario::new("Comet deals damage before removing loyalty and dies when only one remains")
        .permanents(
            P0,
            &[Permanent::new(COMET).counters(CounterKind::Loyalty, 1)],
        )
        .rolls(&[4])
        .actions(&[
            ME.activates(COMET, 0),
            Resolve,
            ME.answers(DecisionKind::ChooseObject, Pick::Player { player: P1 }),
            THEM.life(19),
            ME.controls(COMET, 0),
            ME.has(Zone::Graveyard, COMET, 1),
        ]),
    Scenario::new("Comet rolling 3 removes one loyalty and returns a mana value 2 card")
        .battlefield(P0, &[COMET])
        .graveyard(P0, &[BEAR])
        .rolls(&[3])
        .actions(&[
            ME.activates(COMET, 0),
            Resolve,
            ME.has_loyalty(COMET, 4),
            ME.has(Zone::Hand, BEAR, 1),
        ]),
    Scenario::new("Comet rolling 3 with zero loyalty after leaving still returns a card")
        .interaction(&[SHOCK])
        .permanents(
            P0,
            &[Permanent::new(COMET).counters(CounterKind::Loyalty, 1)],
        )
        .graveyard(P0, &[BEAR])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[SHOCK])
        .rolls(&[3])
        .actions(&[
            ME.activates(COMET, 0),
            THEM.casts(SHOCK),
            THEM.targets(COMET),
            Resolve,
            ME.controls(COMET, 0),
            ME.has(Zone::Hand, BEAR, 1),
        ]),
];

pub const HEX_SCENARIOS: &[Scenario] = &[
    Scenario::new("Maddening Hex deals the rolled damage and stays on an only opponent")
        .interaction(&[SHOCK])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[HEX])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[SHOCK])
        .library(P0, &[names::FOREST, names::FOREST])
        .library(P1, &[names::FOREST, names::FOREST])
        .rolls(&[4])
        .actions(&[
            ME.casts(HEX),
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            THEM.life(16),
            ME.life(18),
            ME.controls(HEX, 1),
        ]),
    POD.interaction(&[ADELINE, URZA, REKI, SHOCK])
        .titled("Maddening Hex deals rolled damage then reattaches to another opponent")
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[HEX])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[SHOCK])
        .battlefield(P2, &[names::MOUNTAIN])
        .hand(P2, &[SHOCK])
        .library(P0, &[names::FOREST, names::FOREST])
        .library(P1, &[names::FOREST, names::FOREST])
        .library(P2, &[names::FOREST, names::FOREST])
        .rolls(&[3, 2])
        .actions(&[
            ME.casts(HEX),
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            THEM.life(37),
            advance_to(3, TurnStep::PrecombatMain),
            Player(P2).casts(SHOCK),
            Player(P2).targets_player(ME),
            Resolve,
            Resolve,
            Player(P2).life(38),
        ]),
];

pub const MINSC_SCENARIOS: &[Scenario] = &[
    Scenario::new("Minsc & Boo creates Boo, buffs it, and sacrificing Boo deals 4 and draws 4")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[MINSC])
        .library(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .library(P1, &[names::FOREST, names::FOREST])
        .actions(&[
            ME.casts(MINSC),
            Resolve,
            Resolve,
            ME.yes(),
            ME.controls("Boo", 1),
            ME.activates(MINSC, 2),
            ME.target_count(1),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(MINSC, 3),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            ME.has_cards(Zone::Hand, 5),
        ]),
    Scenario::new("Minsc & Boo sacrificing a non-Hamster deals damage without drawing")
        .battlefield(P0, &[MINSC, BEAR])
        .library(P0, &[names::FOREST, names::FOREST, names::FOREST])
        .actions(&[
            ME.activates(MINSC, 3),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

pub const DRAGON_SCENARIOS: &[Scenario] = &[
    Scenario::new("Velukan Dragon gets +(roll - 1)/+0 when it attacks")
        .battlefield(P0, &[DRAGON])
        .rolls(&[4])
        .actions(&[
            ME.attacks_with(DRAGON),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(12),
        ]),
    Scenario::new("Velukan Dragon rolling 1 gets +0/+0")
        .battlefield(P0, &[DRAGON])
        .rolls(&[1])
        .actions(&[
            ME.attacks_with(DRAGON),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (COMET, COMET_SCENARIOS),
    (HEX, HEX_SCENARIOS),
    (MINSC, MINSC_SCENARIOS),
    (DRAGON, DRAGON_SCENARIOS),
];
