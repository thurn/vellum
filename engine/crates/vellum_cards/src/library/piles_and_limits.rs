//! Optional targets for each opponent, a choice an opponent makes among several cards, and
//! what an effect reads of one player or of the cost paid for it
//! ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c),
//! [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use super::multiplayer::POD;
use crate::{names, props};

const ASTARION: &str = names::ASTARION_THE_DECADENT;
const CONTINGENCY: &str = names::BANES_CONTINGENCY;
const SIMULACRUM: &str = names::ELMINSTERS_SIMULACRUM;
const PASSAGE: &str = names::GUIDED_PASSAGE;
const MEMORY: &str = names::MODIFY_MEMORY;
const SIGIL: &str = names::SIGIL_OF_MYRKUL;
const BOLT: &str = names::LIGHTNING_BOLT;
const ADELINE: &str = super::multiplayer::ADELINE;
const BEAR: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const OUST: &str = props::SORCERY.card;

/// "For each opponent, up to one target" has a target of its own for each opponent
/// ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)).
pub const ONE_TARGET_FOR_EACH_OPPONENT: &[Scenario] =
    &[
        Scenario::new("Elminster's Simulacrum copies one creature of each opponent")
            .seats(3)
            .hand(P0, &[SIMULACRUM])
            .permanents(P0, &[Permanent::new(names::ISLAND); 6])
            .battlefield(P1, &[BEAR])
            .battlefield(P2, &[ELK])
            .actions(&[
                ME.casts(SIMULACRUM),
                ME.target_count(2),
                ME.targets(BEAR),
                Resolve,
                ME.controls(BEAR, 1),
                ME.controls(ELK, 1),
            ]),
    ];

/// The controller says which opponent chooses
/// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)), and that opponent
/// chooses one card of each kind the library holds.
pub const AN_OPPONENT_CHOOSES_EACH_KIND: &[Scenario] = &[Scenario::new(
    "Guided Passage lets the opponent of your choice pick a creature, a land and another card",
)
.seats(3)
.hand(P0, &[PASSAGE])
.permanents(
    P0,
    &[
        Permanent::new(names::FOREST),
        Permanent::new(names::ISLAND),
        Permanent::new(names::MOUNTAIN),
    ],
)
.library(P0, &[BEAR, ELK, names::PLAINS, names::SWAMP, BOLT, OUST])
.interaction(&[BOLT])
.actions(&[
    ME.casts(PASSAGE),
    Resolve,
    ME.chooses_player(P2_PLAYER),
    Action::answer(P2, DecisionKind::ChooseObject, Pick::Card { card: ELK }),
    Action::answer(
        P2,
        DecisionKind::ChooseObject,
        Pick::Card {
            card: names::PLAINS,
        },
    ),
    Action::answer(P2, DecisionKind::ChooseObject, Pick::Card { card: BOLT }),
    ME.has(Zone::Hand, ELK, 1),
    ME.has(Zone::Hand, names::PLAINS, 1),
    ME.has(Zone::Hand, BOLT, 1),
    ME.has(Zone::Library, BEAR, 1),
])];

/// Each player's own tally: the other opponent's loss does not add to the target's.
pub const LIFE_LOST_BY_THE_TARGET: &[Scenario] =
    &[
        Scenario::new("Astarion's Feed counts only the life its target lost this turn")
            .seats(3)
            .battlefield(P0, &[ASTARION, BEAR, ELK])
            .actions(&[
                ME.attacks_with(BEAR),
                Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.attacks_with(ELK),
                Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                ME.done_attacking(),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
            ]),
    ];

/// A commander you control that the spell targets adds the scry and the card
/// ([CR 903.3d](https://yawgatog.com/resources/magic-rules/#R9033d)).
pub const A_COMMANDER_TARGETED: &[Scenario] = &[POD
    .titled("Bane's Contingency draws a card for a spell aimed at your commander")
    .interaction(&[
        BOLT,
        ADELINE,
        super::multiplayer::URZA,
        super::multiplayer::REKI,
    ])
    .permanents(
        P0,
        &[
            Permanent::new(names::PLAINS),
            Permanent::new(names::PLAINS),
            Permanent::new(names::PLAINS),
            Permanent::new(names::ISLAND),
            Permanent::new(names::ISLAND),
            Permanent::new(names::ISLAND),
        ],
    )
    .permanents(P1, &[Permanent::new(names::MOUNTAIN)])
    .hand(P0, &[CONTINGENCY])
    .library(P0, &[names::ISLAND, names::ISLAND, names::PLAINS])
    .hand(P1, &[BOLT])
    .actions(&[
        ME.casts(ADELINE),
        Resolve,
        ME.passes(),
        Action::cast(P1, BOLT),
        Action::answer(P1, DecisionKind::Target, Pick::Card { card: ADELINE }),
        ME.casts(CONTINGENCY),
        Resolve,
        ME.done_picking(),
        ME.has_cards(Zone::Hand, 1),
        ME.controls(ADELINE, 1),
    ])];

/// One of the two creatures is yours, so no card is drawn; with neither yours, three are.
pub const EXCHANGE_AND_DRAW: &[Scenario] = &[
    Scenario::new("Modify Memory between two opponents draws three cards")
        .seats(3)
        .hand(P0, &[MEMORY])
        .permanents(P0, &[Permanent::new(names::ISLAND); 5])
        .battlefield(P1, &[BEAR])
        .battlefield(P2, &[ELK])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(MEMORY),
            ME.targets(BEAR),
            Resolve,
            THEM.controls(ELK, 1),
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Modify Memory that exchanges your own creature draws nothing")
        .hand(P0, &[MEMORY])
        .permanents(P0, &[Permanent::new(names::ISLAND); 5])
        .battlefield(P0, &[BEAR])
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.casts(MEMORY),
            ME.targets(BEAR),
            Resolve,
            ME.controls(ELK, 1),
            THEM.controls(BEAR, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// The mill that "when you do" waits for didn't happen
/// ([CR 603.12](https://yawgatog.com/resources/magic-rules/#R60312)).
pub const AN_EMPTY_MILL: &[Scenario] =
    &[
        Scenario::new("Sigil of Myrkul with an empty library puts no counter")
            .battlefield(P0, &[SIGIL, BEAR])
            .library(P0, &[])
            .graveyard(P0, &[BEAR, BEAR, ELK, ELK])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.counters(BEAR, CounterKind::PlusOne, 0),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SIMULACRUM, ONE_TARGET_FOR_EACH_OPPONENT),
    (PASSAGE, AN_OPPONENT_CHOOSES_EACH_KIND),
    (ASTARION, LIFE_LOST_BY_THE_TARGET),
    (CONTINGENCY, A_COMMANDER_TARGETED),
    (MEMORY, EXCHANGE_AND_DRAW),
    (SIGIL, AN_EMPTY_MILL),
];

const P2_PLAYER: vellum_scenario_types::Player = vellum_scenario_types::Player(P2);
