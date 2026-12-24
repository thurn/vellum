//! Effects with a choice or a second half: a creature from the defending player's graveyard
//! put onto the battlefield attacking (see [CR 508.4]), a permission that asks what its player
//! controls, "if they do" after "unless" (see [CR 118.12a]), "if it was attacking" asked of a
//! permanent that has left combat (see [CR 608.2h]), a dig whose rest is shuffled, odd or even,
//! and a creature that deals damage to any other target.
//!
//! [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
//! [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_engine::DecisionKind;
use vellum_engine::TurnStep;
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const CHORALE: &str = names::CHORALE_OF_THE_VOID;
const TECHNICIAN: &str = names::POSSIBILITY_TECHNICIAN;
const DIVERT: &str = names::DIVERT_DISASTER;
const BLAST: &str = names::DESCULPTING_BLAST;
const WORLDSIRE: &str = names::FAMISHED_WORLDSIRE;
const MASSACRE: &str = names::MUTINOUS_MASSACRE;
const PAIN: &str = names::PAIN_FOR_ALL;
const AFLAME: &str = names::NIBELHEIM_AFLAME;
const BEARS: &str = names::GRIZZLY_BEARS;
const HERO: &str = names::BENALISH_HERO;
const BOLT: &str = names::LIGHTNING_BOLT;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const GROWTH: &str = names::GIANT_GROWTH;
const BLADE: &str = names::DOOM_BLADE;
const NATURALIZE: &str = names::NATURALIZE;
const DRONE: &str = "Drone Token";
const LANDER: &str = "Lander Token";

const ATTACKING_FROM_THEIR_GRAVEYARD: &[Scenario] =
    &[
        Scenario::new("Chorale of the Void returns the defending player's creature card attacking")
            .battlefield(P0, &[BEARS, SWAMP, SWAMP, SWAMP, SWAMP])
            .hand(P0, &[CHORALE])
            .graveyard(P1, &[HERO])
            .actions(&[
                ME.casts(CHORALE),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                Resolve,
                ME.controls(HERO, 1),
                ME.attacking(HERO, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];

const MAY_PLAY_IF: &[Scenario] = &[
    Scenario::new("Possibility Technician lets its player cast the card while they have a Kavu")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP])
        .hand(P0, &[TECHNICIAN])
        .library(P0, &[BEARS, ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(TECHNICIAN),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("Without a Kavu Possibility Technician's card cannot be cast")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[TECHNICIAN, ISLAND])
        .hand(P1, &[BOLT])
        .library(P0, &[BOLT, ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(TECHNICIAN),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(TECHNICIAN),
            ME.controls(TECHNICIAN, 0),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

const IF_THEY_DO: &[Scenario] = &[
    Scenario::new("Paying Divert Disaster's two makes its caster a Lander")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[DIVERT])
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(DIVERT),
            Resolve,
            THEM.yes(),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.controls(LANDER, 1),
        ]),
    Scenario::new("Declining Divert Disaster's two counters the spell and makes no Lander")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[DIVERT])
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(DIVERT),
            Resolve,
            THEM.no(),
            ME.controls(LANDER, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const IF_IT_WAS_ATTACKING: &[Scenario] =
    &[
        Scenario::new("Desculpting Blast on an attacking creature makes a Drone")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ISLAND, ISLAND])
            .hand(P0, &[BLAST])
            .battlefield(P1, &[BEARS])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(BEARS),
                ME.casts(BLAST),
                THEM.has(Zone::Hand, BEARS, 1),
                ME.controls(DRONE, 1),
            ]),
    ];

const REST_SHUFFLED: &[Scenario] = &[Scenario::new(
    "Famished Worldsire puts the lands it finds onto the battlefield and shuffles",
)
.battlefield(
    P0,
    &[
        FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
    ],
)
.hand(P0, &[WORLDSIRE])
.library(P0, &[ISLAND, BEARS, BEARS])
.library(P1, &[ISLAND])
.actions(&[
    ME.casts(WORLDSIRE),
    Resolve,
    ME.picks_up_to(FOREST),
    ME.done_picking(),
    Resolve,
    ME.picks_up_to(ISLAND),
    ME.controls(ISLAND, 1),
    ME.has(Zone::Library, BEARS, 2),
])];

const ODD_OR_EVEN: &[Scenario] =
    &[
        Scenario::new("Mutinous Massacre destroys the even creatures and takes the odd ones")
            .battlefield(
                P0,
                &[SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .hand(P0, &[MASSACRE])
            .battlefield(P1, &[BEARS, HERO])
            .actions(&[
                ME.casts(MASSACRE),
                Resolve,
                ME.chooses_named("Even"),
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.controls(HERO, 1),
            ]),
    ];

/// "It deals damage equal to its power to each other creature": each of several recipients is
/// dealt the whole amount, and the source is dealt none.
const EACH_OTHER_CREATURE: &[Scenario] = &[Scenario::new(
    "Nibelheim Aflame's creature deals its power to every other creature and none to itself",
)
.battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
.hand(P0, &[AFLAME])
.battlefield(P1, &[BEARS, BEARS])
.actions(&[
    ME.casts(AFLAME),
    Resolve,
    ME.controls(BEARS, 1),
    ME.has(Zone::Graveyard, BEARS, 0),
    THEM.has(Zone::Graveyard, BEARS, 2),
])];

const ANY_OTHER_TARGET: &[Scenario] = &[
    Scenario::new("Pain for All's creature, destroyed in response, deals the power it last had")
        .interaction(&[GROWTH, BLADE])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST])
        .hand(P0, &[PAIN, GROWTH])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[BLADE])
        .actions(&[
            ME.casts(PAIN),
            Resolve,
            ME.targets_player(THEM),
            ME.casts(GROWTH),
            Resolve,
            ME.passes(),
            THEM.casts(BLADE),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, PAIN, 1),
            THEM.life(15),
        ]),
    Scenario::new("Pain for All's creature, destroyed after the Aura was, still deals its power")
        .interaction(&[NATURALIZE, BLADE])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[PAIN, NATURALIZE])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[BLADE])
        .actions(&[
            ME.casts(PAIN),
            Resolve,
            ME.targets_player(THEM),
            ME.casts(NATURALIZE),
            Resolve,
            ME.passes(),
            THEM.casts(BLADE),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(18),
        ]),
    Scenario::new(
        "Pain for All's creature deals its power to a player, and damage to it hurts them again",
    )
    .interaction(&[BOLT])
    .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[PAIN, BOLT])
    .actions(&[
        ME.casts(PAIN),
        Resolve,
        ME.targets_player(THEM),
        Resolve,
        THEM.life(18),
        ME.casts(BOLT),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        THEM.life(15),
    ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CHORALE, ATTACKING_FROM_THEIR_GRAVEYARD),
    (TECHNICIAN, MAY_PLAY_IF),
    (DIVERT, IF_THEY_DO),
    (BLAST, IF_IT_WAS_ATTACKING),
    (WORLDSIRE, REST_SHUFFLED),
    (MASSACRE, ODD_OR_EVEN),
    (PAIN, ANY_OTHER_TARGET),
    (AFLAME, EACH_OTHER_CREATURE),
];
