//! Combat and damage restricted to certain sources and players: damage tripled to opponents that
//! nothing prevents ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)), a player who
//! can't lose life ([CR 119.8](https://yawgatog.com/resources/magic-rules/#R1198)), prevention of
//! what some creatures deal or are dealt ([CR 615.1](https://yawgatog.com/resources/magic-rules/#R6151)),
//! excess damage ([CR 120.4a](https://yawgatog.com/resources/magic-rules/#R1204a)) and combat
//! damage assigned as though unblocked ([CR 510.1c](https://yawgatog.com/resources/magic-rules/#R5101c)).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const ISENGARD: &str = names::ISENGARD_UNLEASHED;
const RESOLVE: &str = names::COURAGEOUS_RESOLVE;
const AMBUSH: &str = names::GALADHRIM_AMBUSH;
const SLICE: &str = names::WINDSWIFT_SLICE;
const MIGHT: &str = names::INDOMITABLE_MIGHT;
const LOSHEEL: &str = names::LOSHEEL_CLOCKWORK_SCHOLAR;
const UNICORN: &str = names::LOYAL_UNICORN;
const RIFT: &str = names::FLAME_RIFT;
const MENDING: &str = names::MENDING_HANDS;
const SALVE: &str = names::HEALING_SALVE;
const BOLT: &str = names::LIGHTNING_BOLT;
const ELVES: &str = names::LLANOWAR_ELVES;
const BEARS: &str = names::GRIZZLY_BEARS;
const WURM: &str = names::CRAW_WURM;
const MEMNITE: &str = names::MEMNITE;
const ELF_WARRIOR: &str = "Elf Warrior Token";
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;

const TRIPLED: &[Scenario] = &[Scenario::new(
    "Isengard Unleashed triples damage to each of two opponents that no shield stops",
)
.interaction(&[RIFT, MENDING])
.seats(3)
.battlefield(
    P0,
    &[
        MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
    ],
)
.hand(P0, &[ISENGARD, RIFT])
.battlefield(P1, &[PLAINS])
.hand(P1, &[MENDING])
.actions(&[
    Player(P0).casts(ISENGARD),
    Resolve,
    Player(P0).casts(RIFT),
    Player(P1).casts(MENDING),
    Player(P1).targets_player(Player(P1)),
    Resolve,
    Player(P0).life(16),
    Player(P1).life(8),
    Player(P2).life(8),
])];

const NO_LIFE_LOST: &[Scenario] = &[
    Scenario::new("Courageous Resolve at 5 life keeps damage from lowering the life total")
        .interaction(&[BOLT, SALVE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[RESOLVE, SALVE])
        .life(P0, 5)
        .library(P0, &[PLAINS])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            ME.casts(RESOLVE),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(5),
            ME.casts(SALVE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.targets_player(ME),
            Resolve,
            ME.life(8),
        ]),
    Scenario::new("Courageous Resolve at 6 life leaves damage lowering the life total")
        .interaction(&[BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .hand(P0, &[RESOLVE])
        .life(P0, 6)
        .library(P0, &[PLAINS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(RESOLVE),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.life(3),
        ]),
];

const NON_ELVES: &[Scenario] = &[Scenario::new(
    "Galadhrim Ambush counts every attacker and prevents only the non-Elf's damage",
)
.interaction(&[ELVES])
.battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
.hand(P0, &[AMBUSH])
.battlefield(P1, &[BEARS, ELVES])
.at(1, P1, TurnStep::BeginningOfCombat)
.actions(&[
    ME.passes(),
    THEM.attacks_with(BEARS),
    THEM.attacks_with(ELVES),
    ME.casts(AMBUSH),
    ME.has(Zone::Battlefield, ELF_WARRIOR, 2),
    ME.answers(DecisionKind::Blocker, Pick::Done),
    advance_to(1, TurnStep::PostcombatMain),
    ME.life(19),
])];

const EXCESS: &[Scenario] = &[
    Scenario::new("Windswift Slice makes an Elf for each point of excess damage")
        .battlefield(P0, &[FOREST, FOREST, FOREST, WURM])
        .hand(P0, &[SLICE])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(SLICE),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Battlefield, ELF_WARRIOR, 4),
        ]),
    Scenario::new("Windswift Slice makes no Elf from damage that is only lethal")
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS])
        .hand(P0, &[SLICE])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(SLICE),
            Resolve,
            ME.has(Zone::Battlefield, ELF_WARRIOR, 0),
        ]),
];

const AS_UNBLOCKED: &[Scenario] = &[Scenario::new(
    "Indomitable Might lets the enchanted creature's controller hit past a blocker",
)
.battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, BEARS])
.hand(P0, &[MIGHT])
.battlefield(P1, &[WURM])
.actions(&[
    ME.casts(MIGHT),
    ME.targets(BEARS),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    THEM.chooses(DecisionKind::Blocker, WURM),
    ME.answers(DecisionKind::YesNo, Pick::Yes),
    advance_to(1, TurnStep::PostcombatMain),
    THEM.life(15),
])];

const HOST_CONTROLLER_CHOOSES: &[Scenario] = &[Scenario::new(
    "Indomitable Might on an opponent's creature leaves the choice to that opponent",
)
.battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, BEARS])
.hand(P0, &[MIGHT])
.battlefield(P1, &[WURM])
.at(1, P1, TurnStep::BeginningOfCombat)
.actions(&[
    ME.casts(MIGHT),
    ME.targets(WURM),
    THEM.attacks_with(WURM),
    ME.chooses(DecisionKind::Blocker, BEARS),
    THEM.answers(DecisionKind::YesNo, Pick::Yes),
    advance_to(1, TurnStep::PostcombatMain),
    ME.life(11),
    ME.has(Zone::Battlefield, BEARS, 1),
])];

const ATTACKING_ARTIFACTS: &[Scenario] =
    &[
        Scenario::new("Losheel draws once a turn as artifact creatures enter")
            .interaction(&[MEMNITE])
            .battlefield(P0, &[LOSHEEL])
            .hand(P0, &[MEMNITE, MEMNITE])
            .library(P0, &[PLAINS, FOREST])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(MEMNITE),
                Resolve,
                Resolve,
                ME.casts(MEMNITE),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];

const PREVENTED_ATTACKING: &[Scenario] = &[Scenario::new(
    "Losheel prevents the combat damage a blocker would deal to an attacking artifact creature",
)
.interaction(&[MEMNITE])
.battlefield(P0, &[LOSHEEL, MEMNITE])
.battlefield(P1, &[BEARS])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(MEMNITE),
    ME.done_attacking(),
    THEM.chooses(DecisionKind::Blocker, BEARS),
    advance_to(1, TurnStep::PostcombatMain),
    ME.has(Zone::Battlefield, MEMNITE, 1),
])];

const COMMANDED: &[Scenario] =
    &[
        Scenario::new("Loyal Unicorn prevents combat damage to its controller's creatures")
            .format(vellum_scenario::GameFormat::Commander)
            .commander(P0, WURM)
            .command_zone(P1, &[BEARS])
            .battlefield(P0, &[WURM, UNICORN, BEARS])
            .battlefield(P1, &[WURM])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, WURM),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Battlefield, BEARS, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ISENGARD, TRIPLED),
    (RESOLVE, NO_LIFE_LOST),
    (AMBUSH, NON_ELVES),
    (SLICE, EXCESS),
    (MIGHT, AS_UNBLOCKED),
    (MIGHT, HOST_CONTROLLER_CHOOSES),
    (LOSHEEL, ATTACKING_ARTIFACTS),
    (LOSHEEL, PREVENTED_ATTACKING),
    (UNICORN, COMMANDED),
];
