//! One spell or ability that damages several players and permanents at the same time, and
//! targets a spell has only while a cost is paid or unpaid
//! ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)).

use vellum_card::CounterKind;
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::{names, props};

const FIRE: &str = names::FIGHT_WITH_FIRE;
const BARRAGE: &str = names::GOBLIN_BARRAGE;
const CHANDRA: &str = names::CHANDRA_BOLD_PYROMANCER;
const LIGHTNING: &str = names::RADIATING_LIGHTNING;
const WHIRLER: &str = names::GOBLIN_CHAINWHIRLER;
const JACE: &str = names::JACE_BELEREN;
const ANGEL: &str = names::SERRA_ANGEL;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const GOBLIN: &str = names::MOGG_FANATIC;
const UNSUMMON: &str = names::UNSUMMON;
const DOWNFALL: &str = names::HEROS_DOWNFALL;
const FIRESONG: &str = names::FIRESONG_AND_SUNSPEAKER;
const PRIDEMATE: &str = names::AJANIS_PRIDEMATE;
const BOLT: &str = names::LIGHTNING_BOLT;
const GRIM: &str = names::GRIM_CONTEST;
const RATS: &str = names::TYPHOID_RATS;
const CHILD: &str = names::CHILD_OF_NIGHT;
const TEZZERET: &str = names::TEZZERET_THE_SEEKER;
const COATING: &str = names::LIQUIMETAL_COATING;
const LEYLINE: &str = names::LEYLINE_OF_ANTICIPATION;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;

/// Casts `card` paying its kicker.
const fn kicked(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// Announces `n` damage for the next target of a divided amount (CR 601.2d).
const fn share(n: u64) -> Action {
    ME.answers(DecisionKind::ChooseObject, Pick::Number { n })
}

const FIRE_WITH_FIRE: &[Scenario] = &[
    Scenario::new(
        "Fight with Fire kicked divides ten among a creature, a player and a planeswalker",
    )
    .seats(3)
    .interaction(&[JACE])
    .hand(P0, &[FIRE])
    .battlefield(P0, &[MOUNTAIN; 9])
    .battlefield(P1, &[ANGEL, JACE])
    .actions(&[
        kicked(FIRE),
        ME.target_count(3),
        ME.targets(ANGEL),
        ME.targets_player(Player(P2)),
        ME.targets(JACE),
        share(4),
        share(5),
        Resolve,
        THEM.has(Zone::Graveyard, ANGEL, 1),
        Player(P2).life(15),
        THEM.has_loyalty(JACE, 2),
        THEM.life(20),
    ]),
    Scenario::new("Fight with Fire loses the share of a target that has left")
        .interaction(&[UNSUMMON])
        .hand(P0, &[FIRE])
        .battlefield(P0, &[MOUNTAIN; 9])
        .battlefield(P1, &[ANGEL, ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            kicked(FIRE),
            ME.target_count(2),
            ME.targets(ANGEL),
            ME.targets_player(THEM),
            share(8),
            THEM.casts(UNSUMMON),
            Resolve,
            THEM.life(18),
            THEM.has(Zone::Hand, ANGEL, 1),
        ]),
    Scenario::new("Fight with Fire unkicked deals five to one creature")
        .interaction(&[JACE])
        .hand(P0, &[FIRE])
        .battlefield(P0, &[MOUNTAIN; 3])
        .battlefield(P1, &[ANGEL, BEARS, JACE])
        .actions(&[
            ME.casts(FIRE),
            ME.targets(ANGEL),
            Resolve,
            THEM.has(Zone::Graveyard, ANGEL, 1),
            THEM.controls(BEARS, 1),
            THEM.has_loyalty(JACE, 3),
            THEM.life(20),
        ]),
];

const BARRAGES: &[Scenario] = &[
    Scenario::new("Goblin Barrage kicked damages a creature and a player")
        .seats(3)
        .interaction(&[GOBLIN])
        .hand(P0, &[BARRAGE])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, GOBLIN])
        .battlefield(P1, &[ANGEL, BEARS])
        .actions(&[
            kicked(BARRAGE),
            ME.targets(ANGEL),
            ME.targets_player(Player(P2)),
            Resolve,
            THEM.has(Zone::Graveyard, ANGEL, 1),
            Player(P2).life(16),
            THEM.life(20),
            ME.has(Zone::Graveyard, GOBLIN, 1),
        ]),
    Scenario::new("Goblin Barrage unkicked damages only a creature")
        .interaction(&[GOBLIN])
        .hand(P0, &[BARRAGE])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, GOBLIN])
        .battlefield(P1, &[ANGEL, BEARS])
        .actions(&[
            ME.casts(BARRAGE),
            ME.targets(ANGEL),
            Resolve,
            THEM.has(Zone::Graveyard, ANGEL, 1),
            THEM.life(20),
            ME.controls(GOBLIN, 1),
        ]),
    Scenario::new("Goblin Barrage still damages the player when the creature has left")
        .interaction(&[UNSUMMON, GOBLIN])
        .hand(P0, &[BARRAGE])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, GOBLIN])
        .battlefield(P1, &[ANGEL, BEARS, ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            kicked(BARRAGE),
            ME.targets(ANGEL),
            ME.targets_player(THEM),
            THEM.casts(UNSUMMON),
            THEM.targets(ANGEL),
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("Goblin Barrage still damages the creature when the planeswalker has left")
        .interaction(&[DOWNFALL, GOBLIN, JACE])
        .hand(P0, &[BARRAGE])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, GOBLIN])
        .battlefield(P1, &[ANGEL, BEARS, JACE, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[DOWNFALL])
        .actions(&[
            kicked(BARRAGE),
            ME.targets(ANGEL),
            ME.targets(JACE),
            THEM.casts(DOWNFALL),
            THEM.targets(JACE),
            Resolve,
            THEM.has(Zone::Graveyard, ANGEL, 1),
            THEM.life(20),
        ]),
];

const CHANDRAS: &[Scenario] = &[
    Scenario::new("Chandra's first ability adds two red mana and damages a player")
        .interaction(&[BOLT])
        .permanents(P0, &[Permanent::new(CHANDRA)])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(CHANDRA, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
        ]),
    Scenario::new("Chandra's last ability damages only the targeted player and what they control")
        .seats(3)
        .interaction(&[JACE])
        .permanents(
            P0,
            &[
                Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 7),
                Permanent::new(SAMBAR),
            ],
        )
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[ANGEL, JACE])
        .actions(&[
            ME.activates(CHANDRA, 2),
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).life(10),
            Player(P2).has(Zone::Graveyard, ANGEL, 1),
            Player(P2).has(Zone::Graveyard, JACE, 1),
            THEM.controls(BEARS, 1),
            THEM.life(20),
            ME.controls(SAMBAR, 1),
        ]),
];

const RADIATING: &[Scenario] = &[
    Scenario::new("Radiating Lightning damages only the targeted player and their creatures")
        .seats(3)
        .interaction(&[ANGEL])
        .hand(P0, &[LIGHTNING])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[SAMBAR])
        .battlefield(P2, &[BEARS, ANGEL])
        .actions(&[
            ME.casts(LIGHTNING),
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).life(17),
            THEM.life(20),
            THEM.controls(SAMBAR, 1),
            Player(P2).controls(ANGEL, 1),
        ]),
    // Both amounts are one damage event, so lifelink gains the life once and Ajani's Pridemate
    // gets one counter.
    Scenario::new("Radiating Lightning with lifelink gains life once")
        .interaction(&[FIRESONG, PRIDEMATE])
        .hand(P0, &[LIGHTNING])
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, FIRESONG, PRIDEMATE],
        )
        .battlefield(P1, &[ANGEL, BEARS])
        .actions(&[
            ME.casts(LIGHTNING),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.life(25),
            ME.pt(PRIDEMATE, 3, 3),
        ]),
];

const CHAINWHIRLERS: &[Scenario] = &[
    Scenario::new("Goblin Chainwhirler damages each opponent and what they control")
        .seats(3)
        .interaction(&[JACE])
        .hand(P0, &[WHIRLER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, SAMBAR])
        .battlefield(P1, &[JACE])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.casts(WHIRLER),
            Resolve,
            Resolve,
            THEM.life(19),
            Player(P2).life(19),
            ME.life(20),
            THEM.has_loyalty(JACE, 2),
            ME.controls(SAMBAR, 1),
        ]),
    // Tezzeret makes Jace, an artifact through Liquimetal Coating, a creature that is still a
    // planeswalker. It is "each creature and planeswalker" once, so it loses one loyalty.
    Scenario::new("Goblin Chainwhirler damages a creature planeswalker once")
        .interaction(&[TEZZERET, COATING, JACE, LEYLINE])
        .at(1, P1, TurnStep::PrecombatMain)
        .hand(P0, &[WHIRLER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, LEYLINE])
        .permanents(
            P1,
            &[
                Permanent::new(TEZZERET).counters(CounterKind::Loyalty, 7),
                Permanent::new(COATING),
                Permanent::new(JACE),
            ],
        )
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.activates(COATING, 0),
            THEM.targets(JACE),
            Resolve,
            THEM.activates(TEZZERET, 2),
            Resolve,
            THEM.passes(),
            ME.casts(WHIRLER),
            Resolve,
            THEM.has_loyalty(JACE, 2),
        ]),
];

/// Each creature deals damage equal to its toughness to the other at once, which is no fight.
const CONTESTS: &[Scenario] = &[Scenario::new(
    "Both creatures of Grim Contest deal damage before either dies, so lifelink still gains",
)
.interaction(&[RATS, CHILD])
.battlefield(P0, &[SWAMP, names::FOREST, SWAMP, RATS])
.hand(P0, &[GRIM])
.battlefield(P1, &[CHILD])
.actions(&[
    ME.casts(GRIM),
    Resolve,
    ME.has(Zone::Graveyard, RATS, 1),
    THEM.has(Zone::Graveyard, CHILD, 1),
    THEM.life(21),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FIRE, FIRE_WITH_FIRE),
    (BARRAGE, BARRAGES),
    (GRIM, CONTESTS),
    (CHANDRA, CHANDRAS),
    (LIGHTNING, RADIATING),
    (WHIRLER, CHAINWHIRLERS),
];
