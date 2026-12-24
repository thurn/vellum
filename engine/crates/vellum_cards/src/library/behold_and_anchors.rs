//! Beholding, one object of a quality in hand or on the battlefield, as a cost and as an
//! instruction (see [CR 701.4a]),
//! and the abilities after the anchor word a permanent chose as it entered (see [CR 614.12c]).
//!
//! [CR 614.12c]: https://yawgatog.com/resources/magic-rules/#R61412c
//! [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a

use vellum_engine::DecisionKind;
use vellum_engine::TurnStep;
use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Pick, Resolve, THEM, advance_to};

use crate::names;
use crate::tokens::TREASURE_TOKEN;

const EXHALE: &str = names::OSSEOUS_EXHALE;
const CAUSTIC: &str = names::CAUSTIC_EXHALE;
const PIERCING: &str = names::PIERCING_EXHALE;
const DISPELLING: &str = names::DISPELLING_EXHALE;
const MOLTEN: &str = names::MOLTEN_EXHALE;
const SARKHAN: &str = names::SARKHAN_DRAGON_ASCENDANT;
const SIEGE: &str = names::HOLLOWMURK_SIEGE;
const MIRROR: &str = names::MIRAGE_MIRROR;
const ORACLE: &str = names::WAR_ORACLE;
const HATCHLING: &str = names::DRAGON_HATCHLING;
const SHIVAN: &str = names::SHIVAN_DRAGON;
const OTHER: &str = names::PEARLED_UNICORN;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const REGIMEN: &str = names::SPARRING_REGIMEN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Player 0 casts Osseous Exhale and beholds a Dragon.
const BEHOLDS: Action = Action::Cast {
    player: P0,
    card: EXHALE,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Player 1's Grizzly Bears attack player 0. Player 1 could answer a spell with the Lightning Bolt
/// they hold, so a spell player 0 casts then waits on the stack.
const ATTACKED: Scenario = Scenario::setup()
    .at(1, P1, TurnStep::BeginningOfCombat)
    .battlefield(P1, &[BEARS, MOUNTAIN])
    .hand(P1, &[BOLT]);

const BEHOLD: &[Scenario] = &[
    ATTACKED
        .titled("Osseous Exhale beholds a Dragon in hand, which stays there")
        .interaction(&[HATCHLING, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[EXHALE, HATCHLING])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.passes(),
            BEHOLDS,
            ME.has(Zone::Hand, HATCHLING, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Hand, HATCHLING, 1),
            ME.life(22),
        ]),
    ATTACKED
        .titled("A Dragon that dies after it was beheld still counts for Osseous Exhale")
        .interaction(&[HATCHLING, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, HATCHLING])
        .hand(P0, &[EXHALE])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.passes(),
            BEHOLDS,
            ME.controls(HATCHLING, 1),
            THEM.casts(BOLT),
            THEM.targets(HATCHLING),
            Resolve,
            ME.has(Zone::Graveyard, HATCHLING, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(22),
        ]),
    ATTACKED
        .titled("Osseous Exhale gains no life when no Dragon was beheld")
        .interaction(&[HATCHLING, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, HATCHLING])
        .hand(P0, &[EXHALE])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.passes(),
            ME.casts(EXHALE),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(20),
        ]),
    ATTACKED
        .titled("Osseous Exhale asks which Dragon to behold, in hand or on the battlefield")
        .interaction(&[HATCHLING, SHIVAN, BOLT])
        .battlefield(P1, &[BEARS, OTHER, MOUNTAIN])
        .battlefield(P0, &[PLAINS, PLAINS, HATCHLING])
        .hand(P0, &[EXHALE, SHIVAN])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(OTHER),
            THEM.passes(),
            BEHOLDS,
            ME.targets(BEARS),
            ME.deciding(DecisionKind::ChooseObject, 2),
        ]),
];

const BEHOLD_OR_PAY: &[Scenario] = &[
    Scenario::new("Caustic Exhale beholds a Dragon in hand and costs no {1}")
        .interaction(&[HATCHLING])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[CAUSTIC, HATCHLING])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(CAUSTIC),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Hand, HATCHLING, 1),
        ]),
    Scenario::new("Caustic Exhale's caster pays {1} and shows no Dragon")
        .interaction(&[HATCHLING])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[CAUSTIC, HATCHLING])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(CAUSTIC),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.tapped(SWAMP, 2),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const FLASH: &[Scenario] = &[
    ATTACKED
        .titled("Molten Exhale is cast on the other player's turn by beholding a Dragon")
        .interaction(&[HATCHLING, BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[MOLTEN, HATCHLING])
        .actions(&[
            THEM.passes(),
            Action::Cast {
                player: P0,
                card: MOLTEN,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Hand, HATCHLING, 1),
        ]),
    Scenario::new("Molten Exhale beholds nothing in its caster's main phase")
        .interaction(&[HATCHLING])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[MOLTEN, HATCHLING])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(MOLTEN),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const SARKHAN_ENTERS: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[MOUNTAIN, MOUNTAIN]);

const MAY_BEHOLD: &[Scenario] = &[
    SARKHAN_ENTERS
        .titled("Sarkhan, Dragon Ascendant beholds a Dragon in hand and creates a Treasure")
        .interaction(&[HATCHLING])
        .hand(P0, &[SARKHAN, HATCHLING])
        .actions(&[
            ME.casts(SARKHAN),
            Resolve,
            Resolve,
            ME.yes(),
            ME.controls(TREASURE_TOKEN, 1),
            ME.has(Zone::Hand, HATCHLING, 1),
        ]),
    SARKHAN_ENTERS
        .titled("Sarkhan, Dragon Ascendant creates no Treasure when no Dragon is beheld")
        .interaction(&[HATCHLING])
        .hand(P0, &[SARKHAN, HATCHLING])
        .actions(&[
            ME.casts(SARKHAN),
            Resolve,
            Resolve,
            ME.no(),
            ME.controls(TREASURE_TOKEN, 0),
        ]),
    SARKHAN_ENTERS
        .titled("Sarkhan, Dragon Ascendant asks nothing without a Dragon to behold")
        .hand(P0, &[SARKHAN, BEARS])
        .actions(&[
            ME.casts(SARKHAN),
            Resolve,
            Resolve,
            ME.controls(TREASURE_TOKEN, 0),
        ]),
];

/// The other enchantment puts a +1/+1 counter on the attacker as well, so each word's ability has
/// its chance to trigger.
const SIEGE_ENTERS: Scenario = Scenario::setup()
    .interaction(&[REGIMEN])
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[SWAMP, FOREST, BEARS, REGIMEN])
    .hand(P0, &[SIEGE])
    .library(P0, &[ISLAND; 3]);

const ANCHORS: &[Scenario] = &[
    SIEGE_ENTERS
        .titled("Hollowmurk Siege asks for one of its two words as it enters")
        .interaction(&[REGIMEN])
        .actions(&[ME.casts(SIEGE), Resolve, ME.deciding(DecisionKind::Mode, 2)]),
    SIEGE_ENTERS
        .titled("Hollowmurk Siege with Sultai chosen draws a card and gives no counter")
        .interaction(&[REGIMEN])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Sultai"),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            Resolve,
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Hollowmurk Siege with Abzan chosen gives a counter and draws nothing")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP, FOREST, BEARS])
        .hand(P0, &[SIEGE])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Abzan"),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Hand, ISLAND, 0),
            THEM.life(17),
        ]),
];

const BECOMES_A_COPY: &[Scenario] = &[Scenario::new(
    "A permanent that becomes a copy of Hollowmurk Siege has neither of its abilities",
)
.interaction(&[SIEGE])
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(P0, &[SWAMP, FOREST, ISLAND, ISLAND, BEARS, MIRROR])
.hand(P0, &[SIEGE])
.library(P0, &[ISLAND; 3])
.actions(&[
    ME.casts(SIEGE),
    Resolve,
    ME.chooses_anchor("Abzan"),
    ME.activates(MIRROR, 0),
    ME.targets(SIEGE),
    Resolve,
    ME.controls(SIEGE, 2),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    Resolve,
    ME.counters(BEARS, CounterKind::PlusOne, 1),
    advance_to(1, TurnStep::PostcombatMain),
    ME.has(Zone::Hand, ISLAND, 0),
    THEM.life(17),
])];

/// A plain cost of beholding, on a spell whose effect asks whether it was paid.
const BITES: &[Scenario] =
    &[
        Scenario::new("Piercing Exhale's caster beholds a Dragon and surveils two cards")
            .interaction(&[HATCHLING, ORACLE])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[FOREST, FOREST, ORACLE])
            .hand(P0, &[PIERCING, HATCHLING])
            .library(P0, &[ISLAND, SWAMP])
            .battlefield(P1, &[BEARS])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: PIERCING,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets(BEARS),
                Resolve,
                ME.picks_up_to(ISLAND),
                ME.picks_up_to(SWAMP),
                ME.has(Zone::Graveyard, ISLAND, 1),
                ME.has(Zone::Graveyard, SWAMP, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.life(23),
            ]),
    ];

const BOLT_COUNTERED: Scenario = Scenario::setup()
    .interaction(&[HATCHLING, BOLT])
    .at(1, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[ISLAND, ISLAND])
    .hand(P0, &[DISPELLING, HATCHLING])
    .hand(P1, &[BOLT]);

const COUNTERS: &[Scenario] = &[
    BOLT_COUNTERED
        .titled("Dispelling Exhale asks for {4} after a Dragon was beheld")
        .interaction(&[HATCHLING, BOLT])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Action::Cast {
                player: P0,
                card: DISPELLING,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            THEM.answers(DecisionKind::YesNo, Pick::Yes),
            THEM.tapped(MOUNTAIN, 5),
            Resolve,
            ME.life(17),
        ]),
    BOLT_COUNTERED
        .titled("Dispelling Exhale asks for {2} when no Dragon was beheld")
        .interaction(&[HATCHLING, BOLT])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(DISPELLING),
            Resolve,
            THEM.answers(DecisionKind::YesNo, Pick::Yes),
            THEM.tapped(MOUNTAIN, 3),
            Resolve,
            ME.life(17),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EXHALE, BEHOLD),
    (CAUSTIC, BEHOLD_OR_PAY),
    (MOLTEN, FLASH),
    (PIERCING, BITES),
    (DISPELLING, COUNTERS),
    (SARKHAN, MAY_BEHOLD),
    (SIEGE, ANCHORS),
    (MIRROR, BECOMES_A_COPY),
];
