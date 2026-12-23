//! Scenarios for equip abilities whose cost is not mana alone, or costs less for some
//! activations, and for Equipment that changes hands ([CR 702.6a]): "Equip is an activated
//! ability of Equipment cards."
//!
//! [CR 702.6a]: https://yawgatog.com/resources/magic-rules/#R7026a

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const GREATSWORD: &str = names::DARK_KNIGHTS_GREATSWORD;
const CLOUD: &str = names::CLOUD_PLANETS_CHAMPION;
const SWORD: &str = names::WARRIORS_SWORD;
const SCIMITAR: &str = names::LEONIN_SCIMITAR;
const FIRION: &str = names::FIRION_WILD_ROSE_WARRIOR;
const FREYA: &str = names::FREYA_CRESCENT;
const GRIMOIRE: &str = names::SUMMONERS_GRIMOIRE;
const COURSER: &str = names::COURSER_OF_KRUPHIX;
const GILGAMESH: &str = names::GILGAMESH_MASTER_AT_ARMS;
const ZACK: &str = names::ZACK_FAIR;
const BEARS: &str = props::GREEN_CREATURE.card;

/// "Equip—Pay 3 life. Activate only once each turn."
pub const LIFE: &[Scenario] =
    &[
        Scenario::new("Dark Knight's Greatsword equips for 3 life, once each turn")
            .battlefield(P0, &[GREATSWORD, BEARS])
            .actions(&[
                ME.activates(GREATSWORD, 2),
                Resolve,
                ME.life(17),
                ME.pt(BEARS, 5, 2),
                ME.can_activate(GREATSWORD, false),
            ]),
    ];

/// "Equip abilities you activate that target Cloud cost {2} less to activate."
pub const DISCOUNT: &[Scenario] =
    &[
        Scenario::new("Equipping Cloud costs {2} less and gives it double strike on your turn")
            .interaction(&[SWORD])
            .battlefield(
                P0,
                &[
                    CLOUD,
                    SWORD,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .actions(&[
                ME.activates(SWORD, 2),
                Resolve,
                ME.tapped(names::MOUNTAIN, 3),
                ME.pt(CLOUD, 7, 6),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CLOUD),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(6),
            ]),
    ];

/// "Spend this mana only to cast an Equipment spell or activate an equip ability."
pub const MANA: &[Scenario] = &[
    Scenario::new("Freya Crescent's mana pays for an equip ability")
        .interaction(&[SWORD])
        .battlefield(
            P0,
            &[
                FREYA,
                SWORD,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.activates(SWORD, 2),
            Resolve,
            ME.tapped(FREYA, 1),
            ME.tapped(names::MOUNTAIN, 4),
            ME.pt(FREYA, 4, 3),
        ]),
];

/// "If that card is an enchantment card, it enters tapped and attacking."
pub const ATTACKING: &[Scenario] = &[Scenario::new(
    "Summoner's Grimoire puts an enchantment creature onto the battlefield attacking",
)
.interaction(&[COURSER])
.battlefield(
    P0,
    &[BEARS, GRIMOIRE, names::FOREST, names::FOREST, names::FOREST],
)
.hand(P0, &[COURSER])
.actions(&[
    ME.activates(GRIMOIRE, 2),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    Resolve,
    ME.picks_up_to(COURSER),
    ME.controls(COURSER, 1),
    THEM.life(16),
])];

/// "When you put one or more Equipment onto the battlefield this way, you may attach one of
/// them to a Samurai you control."
pub const REMEMBERED: &[Scenario] =
    &[
        Scenario::new("Gilgamesh attaches an Equipment it put onto the battlefield")
            .interaction(&[SCIMITAR])
            .battlefield(P0, &[GILGAMESH])
            .library(
                P0,
                &[
                    SCIMITAR,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GILGAMESH),
                Resolve,
                ME.picks_up_to(SCIMITAR),
                ME.yes(),
                ME.pt(GILGAMESH, 7, 7),
            ]),
    ];

/// "Put Zack Fair's counters on that creature and attach an Equipment that was attached to
/// Zack Fair to that creature."
pub const FORMER: &[Scenario] =
    &[
        Scenario::new("Zack Fair passes his counter and Equipment to another creature")
            .interaction(&[SWORD])
            .battlefield(
                P0,
                &[
                    SWORD,
                    BEARS,
                    names::PLAINS,
                    names::PLAINS,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .hand(P0, &[ZACK])
            .actions(&[
                ME.casts(ZACK),
                Resolve,
                ME.activates(SWORD, 2),
                ME.targets(ZACK),
                Resolve,
                ME.activates(ZACK, 1),
                ME.targets(BEARS),
                Resolve,
                ME.has(Zone::Graveyard, ZACK, 1),
                ME.counters(BEARS, CounterKind::PlusOne, 1),
                ME.pt(BEARS, 6, 5),
            ]),
    ];

/// "If that card is an enchantment card": another creature card enters untapped and does not
/// attack.
pub const UNATTACKING: &[Scenario] = &[Scenario::new(
    "Summoner's Grimoire puts another creature onto the battlefield untapped and not attacking",
)
.battlefield(
    P0,
    &[
        BEARS,
        GRIMOIRE,
        names::FOREST,
        names::FOREST,
        names::FOREST,
    ],
)
.hand(P0, &[BEARS])
.actions(&[
    ME.activates(GRIMOIRE, 2),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    Resolve,
    ME.picks_up_to(BEARS),
    ME.controls(BEARS, 2),
    ME.tapped(BEARS, 1),
    THEM.life(18),
])];

/// "Except it has \"This Equipment's equip abilities cost {2} less to activate.\"" The one
/// Plains casts the Scimitar, so only the token's equip, which costs {0}, can be paid for.
pub const TOKEN: &[Scenario] = &[Scenario::new(
    "Firion's token copy equips for {2} less and is sacrificed at the next upkeep",
)
.interaction(&[SCIMITAR])
.battlefield(P0, &[FIRION, BEARS, names::PLAINS])
.hand(P0, &[SCIMITAR])
.library(P0, &[names::ISLAND, names::ISLAND])
.library(P1, &[names::ISLAND, names::ISLAND])
.actions(&[
    ME.casts(SCIMITAR),
    Resolve,
    Resolve,
    ME.controls(SCIMITAR, 2),
    ME.activates(SCIMITAR, 1),
    ME.targets(BEARS),
    Resolve,
    ME.pt(BEARS, 3, 3),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.done_attacking(),
    advance_to(2, TurnStep::Upkeep),
    Resolve,
    ME.controls(SCIMITAR, 1),
])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::DARK_KNIGHTS_GREATSWORD, LIFE),
    (names::CLOUD_PLANETS_CHAMPION, DISCOUNT),
    (names::FREYA_CRESCENT, MANA),
    (names::SUMMONERS_GRIMOIRE, ATTACKING),
    (names::SUMMONERS_GRIMOIRE, UNATTACKING),
    (names::FIRION_WILD_ROSE_WARRIOR, TOKEN),
    (names::GILGAMESH_MASTER_AT_ARMS, REMEMBERED),
    (names::ZACK_FAIR, FORMER),
];
