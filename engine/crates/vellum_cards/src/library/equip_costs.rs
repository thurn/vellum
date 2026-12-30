//! Scenarios for equip abilities whose cost is not mana alone, or costs less for some
//! activations, and for Equipment that changes hands ([CR 702.6a]): "Equip is an activated
//! ability of Equipment cards."
//!
//! [CR 702.6a]: https://yawgatog.com/resources/magic-rules/#R7026a

use vellum_card::{CounterKind, Subtype};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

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
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const BELT: &str = names::BELT_OF_GIANT_STRENGTH;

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
    &[BEARS, GRIMOIRE, names::FOREST, names::FOREST, names::FOREST],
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

const HOOK: &str = names::CAPTAINS_HOOK;
const MYR: &str = names::DARKSTEEL_MYR;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;
const OTHER: &str = props::VANILLA.card;

/// The Equipment triggers once when it comes off, even if both permanents leave together.
/// Its former host may be gone or indestructible when the ability resolves.
pub const UNATTACHED: &[Scenario] = &[
    Scenario::new("Moving Captain's Hook destroys only the former Pirate")
        .battlefield(P0, &[HOOK, BEARS, OTHER, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[props::COLORLESS_CREATURE.card])
        .actions(&[
            ME.activates(HOOK, 2),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 4, 2),
            ME.has_subtype(BEARS, Subtype::Pirate, true),
            ME.has_subtype(BEARS, Subtype::Bear, true),
            ME.activates(HOOK, 2),
            ME.targets(BEARS),
            Resolve,
            stack(0),
            ME.activates(HOOK, 2),
            ME.targets(OTHER),
            Resolve,
            stack(1),
            ME.pt(BEARS, 2, 2),
            ME.has_subtype(BEARS, Subtype::Pirate, false),
            ME.has_subtype(OTHER, Subtype::Pirate, true),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(OTHER, 1),
            stack(0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OTHER),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
        ]),
    Scenario::new("Destroying Captain's Hook also destroys the equipped creature")
        .interaction(&[names::SHATTER])
        .battlefield(
            P0,
            &[
                HOOK,
                BEARS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::SHATTER])
        .actions(&[
            ME.activates(HOOK, 2),
            Resolve,
            ME.casts(names::SHATTER),
            Resolve,
            ME.has(Zone::Graveyard, HOOK, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Protection detaches Captain's Hook and its ability needs no target")
        .interaction(&[names::TEL_JILAD_DEFIANCE])
        .battlefield(P0, &[HOOK, BEARS, FOREST, FOREST, FOREST])
        .hand(P0, &[names::TEL_JILAD_DEFIANCE])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            ME.activates(HOOK, 2),
            Resolve,
            ME.casts(names::TEL_JILAD_DEFIANCE),
            Resolve,
            stack(1),
            ME.pt(BEARS, 2, 2),
            Resolve,
            ME.controls(HOOK, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Captain's Hook cannot destroy the new creature that Cloudshift returns")
        .interaction(&[names::CLOUDSHIFT])
        .battlefield(P0, &[HOOK, BEARS, PLAINS, PLAINS])
        .hand(P0, &[names::CLOUDSHIFT])
        .actions(&[
            ME.activates(HOOK, 2),
            Resolve,
            ME.casts(names::CLOUDSHIFT),
            Resolve,
            stack(1),
            Resolve,
            ME.pt(BEARS, 2, 2),
            ME.has_subtype(BEARS, Subtype::Pirate, false),
        ]),
    Scenario::new("An indestructible creature survives losing Captain's Hook")
        .interaction(&[MYR])
        .battlefield(P0, &[HOOK, MYR, BEARS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(HOOK, 2),
            ME.targets(MYR),
            Resolve,
            ME.activates(HOOK, 2),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.pt(MYR, 0, 1),
            ME.pt(BEARS, 4, 2),
        ]),
    Scenario::new("Planar Cleansing removes Captain's Hook and its creature with one trigger")
        .interaction(&[names::PLANAR_CLEANSING])
        .battlefield(
            P0,
            &[
                HOOK, BEARS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[names::PLANAR_CLEANSING])
        .actions(&[
            ME.activates(HOOK, 2),
            Resolve,
            ME.casts(names::PLANAR_CLEANSING),
            Resolve,
            ME.has(Zone::Graveyard, HOOK, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            stack(1),
            Resolve,
            stack(0),
        ]),
];

const BLADE: &str = names::GHOSTFIRE_BLADE;
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;
/// A white artifact creature.
const HOMUNCULUS: &str = names::COURT_HOMUNCULUS;
const HEADMASTER: &str = names::BUREAU_HEADMASTER;
const WISPS: &str = names::CERULEAN_WISPS;
const IXIDRON: &str = names::IXIDRON;
const ISLAND: &str = names::ISLAND;

/// "This Equipment's equip ability costs {2} less to activate if it targets a colorless
/// creature." The target is chosen before the total cost is found, and that cost then stays as it
/// is (see CR 601.2c and CR 601.2f).
pub const COLORLESS_TARGET: &[Scenario] = &[
    // With one land, the green creature is no target the player could pay for.
    Scenario::new("Ghostfire Blade equips a colorless creature for one mana")
        .battlefield(P0, &[BLADE, ORNITHOPTER, BEARS, PLAINS])
        .actions(&[
            ME.activates(BLADE, 1),
            Resolve,
            ME.tapped(PLAINS, 1),
            ME.pt(ORNITHOPTER, 2, 4),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("Ghostfire Blade equips a green creature for its whole cost")
        .battlefield(P0, &[BLADE, ORNITHOPTER, BEARS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(BLADE, 1),
            ME.targets(BEARS),
            Resolve,
            ME.tapped(PLAINS, 3),
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("Ghostfire Blade costs one mana for the colorless one of two creatures")
        .battlefield(P0, &[BLADE, ORNITHOPTER, BEARS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(BLADE, 1),
            ME.targets(ORNITHOPTER),
            Resolve,
            ME.tapped(PLAINS, 1),
            ME.pt(ORNITHOPTER, 2, 4),
        ]),
    Scenario::new("Ghostfire Blade costs no less for an artifact creature with a color")
        .interaction(&[HOMUNCULUS])
        .battlefield(P0, &[BLADE, HOMUNCULUS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(BLADE, 1),
            Resolve,
            ME.tapped(PLAINS, 3),
            ME.pt(HOMUNCULUS, 4, 4),
        ]),
    Scenario::new("Ghostfire Blade equips a face-down creature for one mana")
        .interaction(&[IXIDRON])
        .battlefield(
            P0,
            &[BLADE, BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[IXIDRON])
        .actions(&[
            ME.casts(IXIDRON),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.activates(BLADE, 1),
            Resolve,
            ME.tapped(ISLAND, 6),
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("A target that gains a color in response does not raise Ghostfire Blade's cost")
        .interaction(&[WISPS])
        .battlefield(P0, &[BLADE, ORNITHOPTER, ISLAND, ISLAND])
        .hand(P0, &[WISPS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(BLADE, 1),
            ME.tapped(ISLAND, 1),
            ME.casts(WISPS),
            Resolve,
            stack(1),
            Resolve,
            ME.tapped(ISLAND, 2),
            ME.pt(ORNITHOPTER, 2, 4),
        ]),
    Scenario::new("Ghostfire Blade costs its whole cost for a creature that became blue")
        .interaction(&[WISPS])
        .battlefield(P0, &[BLADE, ORNITHOPTER, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WISPS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.can_activate(BLADE, true),
            ME.casts(WISPS),
            Resolve,
            ME.can_activate(BLADE, false),
        ]),
    Scenario::new("Two discounts let Ghostfire Blade equip a colorless creature for nothing")
        .interaction(&[HEADMASTER])
        .battlefield(P0, &[BLADE, ORNITHOPTER, HEADMASTER])
        .actions(&[
            ME.activates(BLADE, 1),
            Resolve,
            ME.pt(ORNITHOPTER, 2, 4),
            ME.pt(HEADMASTER, 2, 2),
        ]),
    Scenario::new("Ghostfire Blade does not lower the cost of another Equipment")
        .interaction(&[SWORD])
        .battlefield(
            P0,
            &[BLADE, SWORD, ORNITHOPTER, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .actions(&[ME.can_activate(SWORD, false), ME.can_activate(BLADE, true)]),
    Scenario::new("Each of two Ghostfire Blades lowers only its own equip cost")
        .battlefield(P0, &[BLADE, BLADE, ORNITHOPTER, PLAINS, PLAINS])
        .actions(&[
            ME.activates(BLADE, 1),
            Resolve,
            ME.tapped(PLAINS, 1),
            ME.pt(ORNITHOPTER, 2, 4),
        ]),
];

/// "This ability costs {X} less to activate, where X is the power of the creature it targets."
pub const TARGETS_POWER: &[Scenario] = &[
    Scenario::new("Belt of Giant Strength costs {2} less to equip to a creature with power 2")
        .battlefield(
            P0,
            &[
                BELT, BEARS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .actions(&[
            ME.activates(BELT, 1),
            ME.tapped(PLAINS, 8),
            Resolve,
            ME.pt(BEARS, 10, 10),
        ]),
    Scenario::new("Belt of Giant Strength offers only a target strong enough to be paid for")
        .battlefield(
            P0,
            &[
                BELT, BEARS, WATCHWOLF, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .actions(&[
            ME.activates(BELT, 1),
            ME.tapped(PLAINS, 7),
            Resolve,
            ME.pt(WATCHWOLF, 10, 10),
            ME.pt(BEARS, 2, 2),
            // Its wearer has power 10 now, so equipping it again costs nothing.
            ME.activates(BELT, 1),
            ME.tapped(PLAINS, 7),
        ]),
    // A number below zero counts as zero there (see CR 107.1b).
    Scenario::new("Belt of Giant Strength costs no more for a creature with negative power")
        .interaction(&[names::MARSH_GAS])
        .battlefield(P0, &[BELT, ORNITHOPTER, names::SWAMP])
        .permanents(P0, &[Permanent::new(PLAINS); 10])
        .hand(P0, &[names::MARSH_GAS])
        .actions(&[
            ME.casts(names::MARSH_GAS),
            Resolve,
            ME.pt(ORNITHOPTER, -2, 2),
            ME.activates(BELT, 1),
            ME.tapped(PLAINS, 10),
            Resolve,
            ME.pt(ORNITHOPTER, 8, 10),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BELT, TARGETS_POWER),
    (BLADE, COLORLESS_TARGET),
    (HOOK, UNATTACHED),
    (names::DARK_KNIGHTS_GREATSWORD, LIFE),
    (names::CLOUD_PLANETS_CHAMPION, DISCOUNT),
    (names::FREYA_CRESCENT, MANA),
    (names::SUMMONERS_GRIMOIRE, ATTACKING),
    (names::SUMMONERS_GRIMOIRE, UNATTACKING),
    (names::FIRION_WILD_ROSE_WARRIOR, TOKEN),
    (names::GILGAMESH_MASTER_AT_ARMS, REMEMBERED),
    (names::ZACK_FAIR, FORMER),
];
