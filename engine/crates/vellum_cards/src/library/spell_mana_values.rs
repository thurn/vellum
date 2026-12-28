//! "The total mana value of other spells you've cast this turn" (`vellum_card`'s
//! `Amount::OTHER_SPELLS_CAST_MANA_VALUE`), and other numbers of the spells cast ([`numbers`]).

mod numbers;

use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, stack};

use crate::names;

const TEMPEST: &str = names::CALL_FORTH_THE_TEMPEST;
const TWINCAST: &str = names::TWINCAST;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const BEARS: &str = names::GRIZZLY_BEARS;
/// {X}{R}: "deals X damage to any target".
const BLAZE: &str = names::BLAZE;
const GIANT: &str = names::HILL_GIANT;
const WURM: &str = names::CRAW_WURM;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;

/// Player 0 puts one of the spell's two cascade triggers on the stack before the other.
const FIRST_CASCADE: Action = ME.answers(
    DecisionKind::TriggerOrder,
    Pick::Trigger {
        card: TEMPEST,
        ability: 0,
    },
);

const TEMPESTS: &[Scenario] = &[
    // The library holds only lands, so each cascade finds nothing.
    Scenario::new("Call Forth the Tempest counts a countered spell and leaves itself out")
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                FOREST, FOREST,
            ],
        )
        .hand(P0, &[BEARS, TEMPEST])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS, GIANT, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BEARS),
            THEM.casts(COUNTERSPELL),
            ME.controls(BEARS, 0),
            ME.casts(TEMPEST),
            FIRST_CASCADE,
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            // 2 damage, from the Bears: the opponent's Counterspell is not counted.
            THEM.controls(BEARS, 0),
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("A spell with {X} counts with the value announced for it")
        .interaction(&[BLAZE])
        .battlefield(P0, &[MOUNTAIN; 11])
        .hand(P0, &[BLAZE, TEMPEST])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GIANT, WURM])
        .actions(&[
            ME.casts(BLAZE),
            ME.x(2),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.casts(TEMPEST),
            FIRST_CASCADE,
            Resolve,
            Resolve,
            Resolve,
            // Blaze with X = 2 has mana value 3.
            THEM.controls(GIANT, 0),
            THEM.controls(WURM, 1),
        ]),
    Scenario::new("A spell that cascade cast counts")
        .battlefield(P0, &[MOUNTAIN; 8])
        .hand(P0, &[TEMPEST])
        .library(P0, &[MOUNTAIN, MOUNTAIN, GIANT])
        .battlefield(P1, &[WURM, WURM])
        .actions(&[
            ME.casts(TEMPEST),
            FIRST_CASCADE,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, GIANT),
            Resolve,
            ME.controls(GIANT, 1),
            Resolve,
            Resolve,
            // 4 damage, and none to its controller's own creature.
            THEM.controls(WURM, 0),
            ME.controls(GIANT, 1),
        ]),
    // The copy is not cast (CR 707.10), so both spells its controller cast are other spells to it:
    // 8 and 2. The original then leaves its own 8 out and counts 2.
    Scenario::new("An uncast copy of Call Forth the Tempest counts the original")
        .interaction(&[TWINCAST])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[TEMPEST, TWINCAST])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WURM])
        .actions(&[
            ME.casts(TEMPEST),
            FIRST_CASCADE,
            Resolve,
            Resolve,
            ME.casts(TWINCAST),
            Resolve,
            Resolve,
            THEM.controls(WURM, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TEMPEST, TEMPESTS),
    (numbers::NEV, numbers::NEVS),
    (numbers::INFINISCOPE, numbers::INFINISCOPES),
    (numbers::ROOTHA, numbers::ROOTHAS),
    (numbers::FAMILY, numbers::FAMILIES),
];
