//! What reads the most common color among all permanents, the colors of the spell most recently cast
//! this turn, and those of the mana spent on an activation, and "Sacrifice enchanted creature":
//! - A permanent counts once for each of its colors ([CR 105.2]), tokens and the object that asks
//!   included. Every color tied for most common is one, and no color is while nothing is colored.
//! - A spell or ability asks only as it resolves ([CR 608.2h]), so any permanent is a legal target.
//! - Mana Maze compares a spell with the last one cast, whoever cast it and whatever became of it,
//!   before the new one is announced ([CR 601.3]). A copy of a spell isn't cast ([CR 707.10]).
//! - Protective Sphere's source needs a color of the mana as the ability resolves and again as it
//!   would deal damage ([CR 609.7b]).
//!
//! [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 609.7b]: https://yawgatog.com/resources/magic-rules/#R6097b
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710

use vellum_card::FaceIx;
use vellum_scenario::prelude::{ME, P0, P1, P2, Resolve, Scenario, THEM, TurnStep, Zone};
use vellum_scenario_types::{Player, advance_to};

use super::opponent_rules::castable;
use crate::names;

const GOHAM: &str = names::GOHAM_DJINN;
const HALAM: &str = names::HALAM_DJINN;
const SULAM: &str = names::SULAM_DJINN;
const DEFIANCE: &str = names::HEROIC_DEFIANCE;
const UNMAKING: &str = names::BARRINS_UNMAKING;
const ASSASSIN: &str = names::TSABOS_ASSASSIN;
const MAZE: &str = names::MANA_MAZE;
const SPHERE: &str = names::PROTECTIVE_SPHERE;
const INFUSION: &str = names::BLOODFIRE_INFUSION;

const ALARM: &str = names::RAISE_THE_ALARM;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const BRAINSTORM: &str = names::BRAINSTORM;
const COUNTERSPELL: &str = names::COUNTERSPELL;
/// A red and blue split card: "Fire" for {1}{R} and "Ice" for {1}{U}.
const FIRE_ICE: &str = names::FIRE_ICE;
const GIANT: &str = names::HILL_GIANT;
const GOBLIN: &str = names::RAGING_GOBLIN;
const GROWTH: &str = names::GIANT_GROWTH;
const LIONS: &str = names::SAVANNAH_LIONS;
/// A colorless 0/2 for {0}.
const ORNITHOPTER: &str = names::ORNITHOPTER;
/// "Whenever you activate an ability, if it isn't a mana ability, you may pay {2}. If you do, copy
/// that ability."
const RINGS: &str = names::RINGS_OF_BRIGHTHEARTH;
const SHOCK: &str = names::SHOCK;
const SKELETONS: &str = names::DRUDGE_SKELETONS;
const SOL_RING: &str = names::SOL_RING;
const TREASON: &str = names::ACT_OF_TREASON;
const TWINCAST: &str = names::TWINCAST;
/// A green and white 3/3.
const WATCHWOLF: &str = names::WATCHWOLF;
/// "Target creature becomes blue until end of turn. Untap that creature. Draw a card", for {U}.
const WISPS: &str = names::CERULEAN_WISPS;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const THIRD: Player = Player(P2);

const GOHAM_SCENARIOS: &[Scenario] = &[
    Scenario::new("Goham Djinn counts itself, and shrinks when another color is only tied with it")
        .interaction(&[BOLT, GIANT, GOBLIN])
        .battlefield(P0, &[GOHAM, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[GIANT, GOBLIN, SWAMP])
        .actions(&[
            ME.pt(GOHAM, 5, 5),
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            ME.pt(GOHAM, 3, 3),
        ]),
    Scenario::new("a permanent of two colors counts for each, and so does each token")
        .interaction(&[ALARM])
        .battlefield(P0, &[GOHAM, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .battlefield(P1, &[WATCHWOLF])
        .actions(&[
            ME.pt(GOHAM, 3, 3),
            ME.casts(ALARM),
            Resolve,
            ME.pt(GOHAM, 5, 5),
        ]),
    Scenario::new(
        "Goham Djinn counts the color an effect gives it, not the one it was printed with",
    )
    .interaction(&[WISPS])
    .battlefield(P0, &[GOHAM, ISLAND])
    .hand(P0, &[WISPS])
    .actions(&[
        ME.pt(GOHAM, 3, 3),
        ME.casts(WISPS),
        Resolve,
        ME.pt(GOHAM, 5, 5),
    ]),
];

const HALAM_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Halam Djinn shrinks alone while red is the most common color")
            .interaction(&[GIANT])
            .battlefield(P0, &[HALAM])
            .battlefield(P1, &[GIANT, BEARS])
            .actions(&[ME.pt(HALAM, 4, 3), THEM.pt(GIANT, 3, 3)]),
    ];

const SULAM_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Sulam Djinn shrinks alone while green is the most common color")
            .interaction(&[GIANT])
            .battlefield(P0, &[SULAM])
            .battlefield(P1, &[BEARS, GIANT])
            .actions(&[ME.pt(SULAM, 4, 4), THEM.pt(BEARS, 2, 2)]),
    ];

const DEFIANCE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Heroic Defiance always raises a colorless creature")
        .battlefield(P0, &[ORNITHOPTER, PLAINS, PLAINS])
        .hand(P0, &[DEFIANCE])
        .actions(&[ME.casts(DEFIANCE), Resolve, ME.pt(ORNITHOPTER, 3, 5)]),
    Scenario::new(
        "Heroic Defiance stops raising a creature whose color becomes tied for most common",
    )
    .interaction(&[LIONS, BOLT, GIANT, GOBLIN])
    .battlefield(P0, &[LIONS, PLAINS, PLAINS, MOUNTAIN])
    .hand(P0, &[DEFIANCE, BOLT])
    .battlefield(P1, &[GIANT, GOBLIN, GOBLIN])
    .actions(&[
        ME.casts(DEFIANCE),
        ME.targets(LIONS),
        Resolve,
        // Three red permanents against the Aura and the Lions.
        ME.pt(LIONS, 5, 4),
        ME.casts(BOLT),
        ME.targets(GIANT),
        Resolve,
        ME.pt(LIONS, 2, 1),
    ]),
];

const UNMAKING_SCENARIOS: &[Scenario] = &[
    Scenario::new("Barrin's Unmaking counts colors as it resolves")
        .interaction(&[BOLT, GIANT, GOBLIN])
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[UNMAKING, BOLT])
        .battlefield(P1, &[BEARS, GIANT, GOBLIN])
        .actions(&[
            ME.casts(UNMAKING),
            ME.targets(BEARS),
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("Barrin's Unmaking may target a permanent of a rarer color, and leaves it")
        .interaction(&[GIANT, GOBLIN])
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[UNMAKING])
        .battlefield(P1, &[BEARS, GIANT, GOBLIN])
        .actions(&[
            ME.casts(UNMAKING),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.has(Zone::Graveyard, UNMAKING, 1),
        ]),
    Scenario::new("Barrin's Unmaking leaves a land where no permanent has a color")
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[UNMAKING])
        .battlefield(P1, &[FOREST])
        .actions(&[
            ME.casts(UNMAKING),
            ME.targets(FOREST),
            Resolve,
            THEM.controls(FOREST, 1),
        ]),
];

const ASSASSIN_SCENARIOS: &[Scenario] = &[
    Scenario::new("a creature Tsabo's Assassin destroys can't be regenerated")
        .interaction(&[SKELETONS, BRAINSTORM])
        .battlefield(P0, &[ASSASSIN, ISLAND])
        // P0 can cast it, so they get priority after each object resolves.
        .hand(P0, &[BRAINSTORM])
        .battlefield(P1, &[SKELETONS, SWAMP])
        .actions(&[
            ME.activates(ASSASSIN, 0),
            ME.targets(SKELETONS),
            ME.passes(),
            THEM.activates(SKELETONS, 0),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, SKELETONS, 1),
        ]),
    Scenario::new("Tsabo's Assassin leaves a creature whose color is not most common")
        .interaction(&[GIANT, SKELETONS])
        .battlefield(P0, &[ASSASSIN])
        .battlefield(P1, &[GIANT, SKELETONS])
        .actions(&[
            ME.activates(ASSASSIN, 0),
            ME.targets(GIANT),
            Resolve,
            THEM.controls(GIANT, 1),
        ]),
];

const MAZE_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Mana Maze stops only the colors of the last spell, until a colorless one is cast",
    )
    .interaction(&[BOLT, GIANT, GROWTH])
    .battlefield(P0, &[MAZE, GIANT, MOUNTAIN, MOUNTAIN, FOREST])
    .hand(P0, &[BOLT, BOLT, GROWTH, ORNITHOPTER])
    .actions(&[
        castable(ME, Zone::Hand, BOLT, true),
        ME.casts(BOLT),
        ME.targets_player(THEM),
        Resolve,
        castable(ME, Zone::Hand, BOLT, false),
        castable(ME, Zone::Hand, GROWTH, true),
        ME.casts(ORNITHOPTER),
        Resolve,
        castable(ME, Zone::Hand, BOLT, true),
    ]),
    Scenario::new("Mana Maze forgets the last spell when the turn ends")
        .interaction(&[BOLT])
        .battlefield(P0, &[MAZE, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            castable(THEM, Zone::Hand, BOLT, true),
        ]),
    Scenario::new(
        "a counterspell is the last spell cast, though the one it countered never resolved",
    )
    .interaction(&[BOLT, BRAINSTORM])
    .battlefield(P0, &[MAZE, MOUNTAIN, MOUNTAIN, ISLAND])
    .hand(P0, &[BOLT, BOLT, BRAINSTORM])
    .battlefield(P1, &[ISLAND, ISLAND])
    .hand(P1, &[COUNTERSPELL])
    .actions(&[
        ME.casts(BOLT),
        ME.targets_player(THEM),
        ME.passes(),
        THEM.casts(COUNTERSPELL),
        Resolve,
        castable(ME, Zone::Hand, BRAINSTORM, false),
        castable(ME, Zone::Hand, BOLT, true),
    ]),
    Scenario::new("a copy of a spell is not the last spell cast")
        .interaction(&[BOLT, BRAINSTORM, TWINCAST])
        .battlefield(P0, &[MAZE, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[BOLT, BOLT, BRAINSTORM, TWINCAST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets_player(THEM),
            // The red copy is on the stack above the Bolt, and Twincast is blue.
            castable(ME, Zone::Hand, BRAINSTORM, false),
            castable(ME, Zone::Hand, BOLT, true),
        ]),
    Scenario::new("Mana Maze reads the half of a split card that is cast")
        .interaction(&[BOLT, BRAINSTORM, FIRE_ICE])
        .battlefield(P0, &[MAZE, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[BOLT, BOLT, BRAINSTORM, FIRE_ICE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts_face(FIRE_ICE, FaceIx::BACK),
            ME.targets(MOUNTAIN),
            Resolve,
            castable(ME, Zone::Hand, BRAINSTORM, false),
            castable(ME, Zone::Hand, BOLT, true),
        ]),
    Scenario::new("Mana Maze stops each of three opponents")
        .interaction(&[BOLT, BRAINSTORM])
        .seats(4)
        .battlefield(P0, &[MAZE, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P2, &[MOUNTAIN, ISLAND])
        .hand(P2, &[BOLT, BRAINSTORM])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            castable(THIRD, Zone::Hand, BOLT, false),
        ]),
];

const SPHERE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Protective Sphere prevents the damage of a source of the color of its mana")
        .interaction(&[BOLT])
        .battlefield(P0, &[SPHERE, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.activates(SPHERE, 0),
            Resolve,
            Resolve,
            ME.life(19),
        ]),
    Scenario::new("Protective Sphere finds no source of a color that was not spent")
        .interaction(&[BOLT])
        .battlefield(P0, &[SPHERE, PLAINS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.activates(SPHERE, 0),
            Resolve,
            Resolve,
            ME.life(16),
        ]),
    Scenario::new(
        "colorless mana spent on Protective Sphere prevents nothing, even colorless damage",
    )
    .interaction(&[SOL_RING, DEFIANCE])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[SPHERE, SOL_RING])
    .battlefield(P1, &[ORNITHOPTER, PLAINS, PLAINS])
    .hand(P1, &[DEFIANCE])
    .actions(&[
        THEM.casts(DEFIANCE),
        Resolve,
        THEM.passes(),
        ME.activates(SPHERE, 0),
        Resolve,
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(ORNITHOPTER),
        advance_to(2, TurnStep::EndOfCombat),
        ME.life(16),
    ]),
    Scenario::new("a source that changes color after Protective Sphere resolved deals its damage")
        .interaction(&[GIANT, WISPS])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SPHERE, MOUNTAIN])
        .battlefield(P1, &[GIANT, ISLAND])
        .hand(P1, &[WISPS])
        .actions(&[
            THEM.passes(),
            ME.activates(SPHERE, 0),
            Resolve,
            THEM.casts(WISPS),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            advance_to(2, TurnStep::EndOfCombat),
            ME.life(16),
        ]),
    Scenario::new("no mana was spent on a copy of Protective Sphere's ability")
        .interaction(&[BOLT, SHOCK, RINGS])
        .battlefield(P0, &[SPHERE, RINGS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT, SHOCK])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            ME.activates(SPHERE, 0),
            Resolve,
            ME.yes(),
            // The copy resolves first and shields from nothing, so one of the two spells still
            // deals its damage.
            Resolve,
            Resolve,
            ME.picks(BOLT),
            Resolve,
            Resolve,
            ME.life(17),
        ]),
];

const INFUSION_SCENARIOS: &[Scenario] = &[
    Scenario::new("Bloodfire Infusion deals the power the sacrificed creature last had")
        .interaction(&[GIANT, GROWTH, names::CRAW_WURM])
        .battlefield(P0, &[GIANT, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[INFUSION, GROWTH])
        .battlefield(P1, &[names::CRAW_WURM])
        .actions(&[
            ME.casts(INFUSION),
            Resolve,
            ME.casts(GROWTH),
            ME.targets(GIANT),
            Resolve,
            ME.activates(INFUSION, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
            ME.has(Zone::Graveyard, INFUSION, 1),
            Resolve,
            THEM.has(Zone::Graveyard, names::CRAW_WURM, 1),
            ME.life(20),
            THEM.life(20),
        ]),
    Scenario::new("Bloodfire Infusion leaves a creature that an opponent takes")
        .interaction(&[GIANT, TREASON])
        .battlefield(P0, &[GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[INFUSION])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[TREASON])
        .actions(&[
            ME.casts(INFUSION),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(TREASON),
            Resolve,
            ME.has(Zone::Graveyard, INFUSION, 1),
            THEM.controls(GIANT, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GOHAM, GOHAM_SCENARIOS),
    (HALAM, HALAM_SCENARIOS),
    (SULAM, SULAM_SCENARIOS),
    (DEFIANCE, DEFIANCE_SCENARIOS),
    (UNMAKING, UNMAKING_SCENARIOS),
    (ASSASSIN, ASSASSIN_SCENARIOS),
    (MAZE, MAZE_SCENARIOS),
    (SPHERE, SPHERE_SCENARIOS),
    (INFUSION, INFUSION_SCENARIOS),
];
