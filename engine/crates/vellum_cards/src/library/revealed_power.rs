//! A spell that reads the power of the card revealed to cast it, and a spell whose modes may take
//! a spell or a creature off the game.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM};

use crate::{names, props};

const PRESENCE: &str = names::TITANS_PRESENCE;
const EXPULSION: &str = names::BRUTAL_EXPULSION;
/// A 2/2 with devoid, so it is black in its cost and colorless as a card.
const DRONE: &str = names::CULLING_DRONE;
/// A colorless -1/-1.
const PARASITE: &str = names::SPINAL_PARASITE;
const SEER: &str = names::THOUGHT_KNOT_SEER;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const AXE: &str = names::LIGHTNING_AXE;
const PASSAGE: &str = names::SHIELDED_PASSAGE;
const TERROR: &str = names::TERROR;
const CONTROL: &str = names::CONTROL_MAGIC;
const EIGHT: &[&str] = &[
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::MOUNTAIN,
    names::MOUNTAIN,
];
const WASTES: &[&str] = &[names::WASTES; 3];
const COLORS: &[&str] = &[
    names::ISLAND,
    names::ISLAND,
    names::MOUNTAIN,
    names::MOUNTAIN,
];

/// The mode printed at `index`, counted from 0.
const fn mode(index: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// No more modes.
const NO_MORE: Action = ME.answers(DecisionKind::Mode, Pick::Pass);

/// "If it’s not, use its power as it last existed in your hand" (Titan's Presence's ruling), and
/// a negative power compares as it is ([CR 107.1b]): "If a calculation or comparison needs to use
/// a negative value, it does so."
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
pub const REVEALED_POWER: &[Scenario] = &[
    Scenario::new("Titan's Presence exiles a creature as big as the devoid card it revealed")
        .interaction(&[DRONE])
        .hand(P0, &[PRESENCE, DRONE])
        .battlefield(P0, WASTES)
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(PRESENCE),
            THEM.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Hand, DRONE, 1),
        ]),
    Scenario::new("Titan's Presence leaves a creature bigger than the card it revealed")
        .interaction(&[DRONE, SEER])
        .hand(P0, &[PRESENCE, DRONE])
        .battlefield(P0, WASTES)
        .battlefield(P1, &[SEER])
        .actions(&[
            ME.casts(PRESENCE),
            THEM.controls(SEER, 1),
            ME.has(Zone::Graveyard, PRESENCE, 1),
        ]),
    Scenario::new("Titan's Presence uses the power of a revealed card that was then discarded")
        .interaction(&[DRONE, AXE])
        .hand(P0, &[PRESENCE, DRONE, AXE])
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .battlefield(P1, &[BEARS, WOLF])
        .actions(&[
            ME.casts(PRESENCE),
            ME.targets(BEARS),
            ME.casts(AXE),
            ME.targets(WOLF),
            ME.has(Zone::Graveyard, DRONE, 1),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("A revealed card with -1 power exiles no creature with 0 power")
        .interaction(&[PARASITE])
        .hand(P0, &[PRESENCE, PARASITE])
        .battlefield(P0, WASTES)
        .battlefield(P1, &[THOPTER])
        .actions(&[ME.casts(PRESENCE), THEM.controls(THOPTER, 1)]),
];

/// "The exile effect applies to that permanent even if Brutal Expulsion deals no damage to it (due
/// to a prevention effect)" (Brutal Expulsion's ruling).
pub const EXPULSIONS: &[Scenario] = &[
    Scenario::new("Brutal Expulsion returns a spell and damages a creature")
        .hand(P0, &[EXPULSION])
        .battlefield(P0, COLORS)
        .battlefield(P1, &[names::FOREST, names::FOREST, THOPTER])
        .hand(P1, &[BEARS])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(EXPULSION),
            mode(0),
            mode(1),
            ME.targets(BEARS),
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Exile, THOPTER, 1),
        ]),
    Scenario::new("Brutal Expulsion returns a stolen creature to its owner's hand")
        .interaction(&[CONTROL])
        .hand(P0, &[CONTROL, EXPULSION])
        .battlefield(P0, EIGHT)
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(CONTROL),
            Resolve,
            ME.controls(BEARS, 1),
            ME.casts(EXPULSION),
            mode(0),
            mode(1),
            THEM.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, CONTROL, 1),
        ]),
    Scenario::new("Brutal Expulsion exiles a creature it dealt no damage to")
        .interaction(&[PASSAGE, TERROR, SEER])
        .hand(P0, &[EXPULSION, TERROR])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .battlefield(P1, &[names::PLAINS, SEER])
        .hand(P1, &[PASSAGE])
        .actions(&[
            ME.casts(EXPULSION),
            mode(1),
            NO_MORE,
            ME.passes(),
            THEM.casts(PASSAGE),
            Resolve,
            Resolve,
            THEM.controls(SEER, 1),
            ME.casts(TERROR),
            THEM.has(Zone::Exile, SEER, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(PRESENCE, REVEALED_POWER), (EXPULSION, EXPULSIONS)];
