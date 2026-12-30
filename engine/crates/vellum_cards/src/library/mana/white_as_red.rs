//! "You may spend white mana as though it were red mana." It "affects only how the player may pay a
//! cost" (see [CR 609.4b]), of a spell, an ability or a resolving effect alike.
//!
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Resolve, THEM};

use crate::{names, props};

const SUNGLASSES: &str = names::SUNGLASSES_OF_URZA;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const SHOCK: &str = names::SHOCK;
/// A 2/2 for {R/G}{R/G}.
const EMISSARY: &str = names::BURNING_TREE_EMISSARY;
/// "{R}: This creature gets +1/+0 until end of turn."
const BREATHER: &str = names::SHIVAN_DRAGON;

pub const WHITE_AS_RED: &[Scenario] = &[
    Scenario::new("White mana casts a red spell")
        .interaction(&[SHOCK])
        .battlefield(P0, &[SUNGLASSES, PLAINS])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.tapped(PLAINS, 1),
        ]),
    Scenario::new("White mana pays a hybrid symbol with a red half")
        .interaction(&[EMISSARY])
        .battlefield(P0, &[SUNGLASSES, PLAINS, PLAINS])
        .hand(P0, &[EMISSARY])
        .actions(&[ME.casts(EMISSARY), Resolve, ME.controls(EMISSARY, 1)]),
    Scenario::new("White mana activates an ability that costs red mana")
        .interaction(&[BREATHER])
        .battlefield(P0, &[SUNGLASSES, PLAINS, BREATHER])
        .actions(&[
            ME.activates(BREATHER, 0),
            Resolve,
            ME.tapped(PLAINS, 1),
            ME.pt(BREATHER, 6, 5),
        ]),
    Scenario::new("Red mana is spent before white mana for a red spell")
        .interaction(&[SHOCK])
        .battlefield(P0, &[SUNGLASSES, PLAINS, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            ME.tapped(MOUNTAIN, 1),
            ME.tapped(PLAINS, 0),
        ]),
    Scenario::new("An opponent's permission lets nobody else spend white mana as red")
        .interaction(&[SHOCK])
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[SUNGLASSES])
        .hand(P0, &[SHOCK, props::EQUIPMENT.card])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: SHOCK,
            available: false,
        })]),
];
