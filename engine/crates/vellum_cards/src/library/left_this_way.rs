//! What a resolution destroyed or exiled, counted by what it was and who controlled it
//! ([`vellum_card::Amount::DestroyedMatching`], [`vellum_card::Amount::PowerExiledMatching`]),
//! and artifacts that reach a graveyard from the battlefield or from anywhere else, told apart.

use vellum_card::{CounterKind, TurnStep};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::{names, props};

const CONFLICT: &str = names::CEASELESS_CONFLICT;
const OVERSIMPLIFY: &str = names::OVERSIMPLIFY;
const ULTRON: &str = names::ULTRON_THE_ANNIHILATOR;
const AUXILIARY: &str = names::ULTRONS_AUXILIARY;
const TREASON: &str = names::ACT_OF_TREASON;
const RIP: &str = names::REST_IN_PEACE;
const WARD: &str = props::REGENERATION.card;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const HOLE: &str = props::ARTIFACT.card;
const SPIRIT: &str = "Spirit Token";
const FRACTAL: &str = "Fractal Token";
const ROBOT: &str = "Robot Villain Token";
/// The first of the Auxiliary's two triggers.
const FROM_LIBRARY: Pick = Pick::Trigger {
    card: AUXILIARY,
    ability: 1,
};
/// The third player.
const OTHER: Player = Player(P2);

const DESTROYED: &[Scenario] = &[
    Scenario::new("Only nontoken creatures you controlled come back as Spirits")
        .hand(P0, &[CONFLICT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS, SAMBAR])
        .permanents(P0, &[Permanent::token(SPIRIT)])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(CONFLICT),
            Resolve,
            ME.controls(SPIRIT, 2),
            THEM.controls(SPIRIT, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("With no creature of yours destroyed, there is no Spirit")
        .hand(P0, &[CONFLICT])
        .battlefield(P0, &[PLAINS; 5])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(CONFLICT),
            Resolve,
            ME.controls(SPIRIT, 0),
            THEM.controls(SPIRIT, 0),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("A creature you had taken control of counts as yours")
        .interaction(&[TREASON])
        .hand(P0, &[CONFLICT, TREASON])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.casts(CONFLICT),
            Resolve,
            ME.controls(SPIRIT, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("A regenerated creature was not destroyed")
        .hand(P0, &[CONFLICT, WARD])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS, SAMBAR,
            ],
        )
        .actions(&[
            ME.casts(WARD),
            ME.targets(BEARS),
            Resolve,
            ME.casts(CONFLICT),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(SPIRIT, 1),
        ]),
    Scenario::new("A destroyed creature that was exiled instead was still destroyed")
        .interaction(&[RIP])
        .hand(P0, &[CONFLICT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS, RIP])
        .actions(&[
            ME.casts(CONFLICT),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.controls(SPIRIT, 1),
        ]),
    Scenario::new("The other player of three who casts it counts only their own creatures")
        .seats(3)
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P1, &[CONFLICT])
        .battlefield(P0, &[BEARS])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, SAMBAR])
        .battlefield(P2, &[BEARS])
        .actions(&[
            THEM.casts(CONFLICT),
            Resolve,
            THEM.controls(SPIRIT, 1),
            ME.controls(SPIRIT, 0),
            OTHER.controls(SPIRIT, 0),
        ]),
];

/// The spell and its mana.
const SIMPLIFYING: Scenario = Scenario::setup()
    .hand(P0, &[OVERSIMPLIFY])
    .battlefield(P0, &[FOREST, FOREST, FOREST, ISLAND, ISLAND]);

const EXILED: &[Scenario] = &[
    SIMPLIFYING
        .titled("Each Fractal is as large as its own player's creatures were")
        .permanents(
            P0,
            &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            ME.casts(OVERSIMPLIFY),
            Resolve,
            ME.token_pt(FRACTAL, 3, 3),
            THEM.token_pt(FRACTAL, 4, 4),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
    SIMPLIFYING
        .titled("A player of three with no creature gets a Fractal that dies")
        .seats(3)
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[SAMBAR, BEARS])
        .actions(&[
            ME.casts(OVERSIMPLIFY),
            Resolve,
            ME.controls(FRACTAL, 0),
            THEM.token_pt(FRACTAL, 2, 2),
            OTHER.token_pt(FRACTAL, 4, 4),
        ]),
    Scenario::new("The power of a creature you had taken counts for you")
        .interaction(&[TREASON])
        .hand(P0, &[OVERSIMPLIFY, TREASON])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.casts(OVERSIMPLIFY),
            Resolve,
            ME.token_pt(FRACTAL, 2, 2),
            THEM.controls(FRACTAL, 0),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
];

const LOST_LIFE: &[Scenario] = &[
    // Ultron and the Thopter die at once, and an ability that sees a permanent leave looks back.
    Scenario::new("Ultron sees another artifact die with it, and not itself")
        .interaction(&[CONFLICT])
        .hand(P0, &[CONFLICT])
        .battlefield(
            P0,
            &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ULTRON, THOPTER],
        )
        .actions(&[
            ME.casts(CONFLICT),
            Resolve,
            Resolve,
            THEM.life(19),
            ME.life(20),
        ]),
    Scenario::new("Each opponent of two loses life as an artifact token dies")
        .seats(3)
        .interaction(&[names::SHATTER])
        .hand(P0, &[names::SHATTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, ULTRON])
        .permanents(P0, &[Permanent::token(ROBOT)])
        .actions(&[
            ME.casts(names::SHATTER),
            ME.targets(ROBOT),
            Resolve,
            Resolve,
            THEM.life(19),
            OTHER.life(19),
            ME.life(20),
        ]),
];

const GREW: &[Scenario] = &[
    Scenario::new("Each artifact card milled at once triggers once, and nothing else does")
        .interaction(&[names::TOME_SCOUR])
        .hand(P0, &[names::TOME_SCOUR])
        .battlefield(P0, &[ISLAND, AUXILIARY])
        .library(P0, &[HOLE, ISLAND, THOPTER, BEARS, ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::TOME_SCOUR),
            ME.targets_player(ME),
            Resolve,
            // One trigger for each, in the order their controller chooses.
            ME.answers(DecisionKind::TriggerOrder, FROM_LIBRARY),
            Resolve,
            Resolve,
            ME.counters(AUXILIARY, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Another artifact that dies counts once, from the battlefield alone")
        .interaction(&[names::SHATTER])
        .hand(P0, &[names::SHATTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, AUXILIARY, HOLE])
        .actions(&[
            ME.casts(names::SHATTER),
            ME.targets(HOLE),
            Resolve,
            Resolve,
            ME.counters(AUXILIARY, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("An artifact that goes to another player's graveyard does not count")
        .interaction(&[names::SHATTER])
        .hand(P0, &[names::SHATTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, AUXILIARY])
        .battlefield(P1, &[HOLE])
        .actions(&[
            ME.casts(names::SHATTER),
            ME.targets(HOLE),
            Resolve,
            ME.counters(AUXILIARY, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("An artifact exiled instead reaches no graveyard")
        .interaction(&[names::SHATTER, RIP])
        .hand(P0, &[names::SHATTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, AUXILIARY, HOLE, RIP])
        .actions(&[
            ME.casts(names::SHATTER),
            ME.targets(HOLE),
            Resolve,
            ME.has(Zone::Exile, HOLE, 1),
            ME.counters(AUXILIARY, CounterKind::PlusOne, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CONFLICT, DESTROYED),
    (OVERSIMPLIFY, EXILED),
    (ULTRON, LOST_LIFE),
    (AUXILIARY, GREW),
];
