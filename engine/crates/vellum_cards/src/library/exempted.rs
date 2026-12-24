//! Permanents whose static abilities the layers, the targeting rules and the triggers read of
//! something other than themselves: hexproof only on the turn an Aura entered, a player who is
//! enchanted ([CR 303.4b]), hexproof that one player ignores, ward that doesn't trigger, and the
//! activated abilities of other creatures on the battlefield. Also damage that several sources
//! deal at once ([CR 603.2c]).
//!
//! [CR 303.4b]: https://yawgatog.com/resources/magic-rules/#R3034b
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const RESCUE: &str = names::SHARDMAGES_RESCUE;
const WOUND: &str = names::GRIEVOUS_WOUND;
const NOWHERE: &str = names::NOWHERE_TO_RUN;
const MARVIN: &str = names::MARVIN_MURDEROUS_MIMIC;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const BOLT: &str = names::LIGHTNING_BOLT;
const HELIX: &str = names::LIGHTNING_HELIX;
/// A 1/1 with hexproof that can't be blocked.
const STALKER: &str = names::INVISIBLE_STALKER;
/// A 2/2 with hexproof from black.
const KNIGHT: &str = names::KNIGHT_OF_GRACE;
/// A 3/1 with flying and ward {2}.
const AERIALIST: &str = names::WATERFALL_AERIALIST;
/// "{T}: This creature deals 1 damage to any target."
const SORCERER: &str = names::PRODIGAL_SORCERER;
/// "{1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn."
const ROOTWALLA: &str = names::ROOTWALLA;
const ELVES: &str = names::LLANOWAR_ELVES;

/// "As long as this Aura entered this turn, enchanted creature has hexproof."
pub const HEXPROOF_ON_THE_TURN_IT_ENTERED: &[Scenario] = &[
    Scenario::new("the enchanted creature has hexproof on the turn its Aura entered")
        .interaction(&[SWORDS])
        .battlefield(P0, &[BEARS, names::PLAINS])
        .hand(P0, &[RESCUE])
        .battlefield(P1, &[GIANT, names::PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            ME.casts(RESCUE),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.passes(),
            // Its only legal target is its caster's own creature.
            THEM.casts(SWORDS),
            THEM.controls(GIANT, 0),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("the hexproof ends as the next turn begins")
        .interaction(&[SWORDS])
        .permanents(
            P0,
            &[Permanent::new(BEARS).sick(), Permanent::new(names::PLAINS)],
        )
        .hand(P0, &[RESCUE])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            ME.casts(RESCUE),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(BEARS, 3, 3),
            THEM.casts(SWORDS),
            ME.controls(BEARS, 0),
            ME.has(Zone::Graveyard, RESCUE, 1),
        ]),
];

/// "Enchanted player can't gain life. Whenever enchanted player is dealt damage, they lose half
/// their life, rounded up."
pub const ENCHANTED_PLAYER: &[Scenario] = &[
    Scenario::new("the enchanted player gains no life and the Aura's controller does")
        .interaction(&[HELIX])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .hand(P0, &[WOUND, HELIX])
        .battlefield(P1, &[names::MOUNTAIN, names::PLAINS])
        .hand(P1, &[HELIX])
        .actions(&[
            ME.casts(WOUND),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            THEM.casts(HELIX),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
            THEM.life(20),
            ME.casts(HELIX),
            ME.targets_player(THEM),
            Resolve,
            ME.life(20),
            THEM.life(17),
            // Half of 17, rounded up, is 9.
            Resolve,
            THEM.life(8),
        ]),
    Scenario::new("two creatures' combat damage is dealt to the enchanted player at once")
        .battlefield(
            P0,
            &[
                BEARS,
                GIANT,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[WOUND])
        .actions(&[
            ME.casts(WOUND),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(GIANT),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(15),
            stack(1),
            Resolve,
            THEM.life(7),
        ]),
    Scenario::new("damage to the Aura's controller doesn't make it trigger")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[WOUND])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(WOUND),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.life(17),
            stack(0),
        ]),
];

/// "Creatures your opponents control can be the targets of spells and abilities as though they
/// didn't have hexproof."
pub const TARGETS_DESPITE_HEXPROOF: &[Scenario] = &[
    Scenario::new("its own enters trigger targets a creature with hexproof")
        .interaction(&[STALKER])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P0, &[NOWHERE])
        .battlefield(P1, &[STALKER])
        .actions(&[
            ME.casts(NOWHERE),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(STALKER, 0),
        ]),
    Scenario::new("a black ability targets a creature with hexproof from black")
        .interaction(&[KNIGHT])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P0, &[NOWHERE])
        .battlefield(P1, &[KNIGHT])
        .actions(&[
            ME.casts(NOWHERE),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(KNIGHT, 0),
        ]),
    Scenario::new("its controller's own creature keeps its hexproof")
        .interaction(&[STALKER, SWORDS])
        .battlefield(P0, &[NOWHERE, STALKER])
        .battlefield(P1, &[GIANT, names::PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            THEM.casts(SWORDS),
            ME.controls(STALKER, 1),
            THEM.controls(GIANT, 0),
        ]),
    Scenario::new("another opponent still can't target the creature with hexproof")
        .interaction(&[STALKER, SWORDS])
        .seats(3)
        .at(3, P2, TurnStep::PrecombatMain)
        .battlefield(P0, &[NOWHERE])
        .battlefield(P1, &[STALKER])
        .battlefield(P2, &[GIANT, names::PLAINS])
        .hand(P2, &[SWORDS])
        .actions(&[
            Player(P2).casts(SWORDS),
            THEM.controls(STALKER, 1),
            Player(P2).controls(GIANT, 0),
        ]),
];

/// "Ward abilities of those creatures don't trigger."
pub const WARD_THAT_DOESNT_TRIGGER: &[Scenario] = &[
    Scenario::new("an opponent's creature is targeted and its ward doesn't trigger")
        .interaction(&[AERIALIST, BOLT])
        .battlefield(P0, &[NOWHERE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[AERIALIST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(AERIALIST),
            stack(1),
            Resolve,
            THEM.controls(AERIALIST, 0),
        ]),
    Scenario::new("the ward of its controller's own creature triggers")
        .interaction(&[AERIALIST, BOLT])
        .battlefield(P0, &[NOWHERE, AERIALIST])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(AERIALIST),
            // Its caster can't pay {2}.
            ME.controls(AERIALIST, 1),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
];

/// "Marvin has all activated abilities of creatures you control that don't have the same name as
/// this creature."
pub const ABILITIES_OF_OTHER_CREATURES: &[Scenario] = &[
    Scenario::new("it has the activated ability of a creature its controller controls")
        .interaction(&[SORCERER])
        .battlefield(P0, &[MARVIN, SORCERER])
        .actions(&[
            ME.activates_lent(MARVIN, 0, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            ME.tapped(MARVIN, 1),
            ME.tapped(SORCERER, 0),
        ]),
    Scenario::new("an ability another effect gave the creature is lent too")
        .interaction(&[names::HERMETIC_STUDY])
        .permanents(
            P0,
            &[
                Permanent::new(BEARS).sick(),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::HERMETIC_STUDY, MARVIN])
        .library(P0, &[names::ISLAND; 4])
        .library(P1, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(names::HERMETIC_STUDY),
            Resolve,
            ME.casts(MARVIN),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates_lent(MARVIN, 1, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            ME.tapped(MARVIN, 1),
            ME.tapped(BEARS, 0),
        ]),
    Scenario::new("an ability activated once each turn has its own use for each creature")
        .interaction(&[ROOTWALLA])
        .battlefield(
            P0,
            &[
                MARVIN,
                ROOTWALLA,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.activates(ROOTWALLA, 0),
            Resolve,
            ME.pt(ROOTWALLA, 4, 4),
            ME.activates_lent(MARVIN, 0, 0),
            Resolve,
            ME.pt(MARVIN, 4, 4),
            ME.pt(ROOTWALLA, 4, 4),
            // Neither can be activated again this turn.
            ME.can_activate(MARVIN, false),
            ME.can_activate(ROOTWALLA, false),
        ]),
    Scenario::new("it taps for the mana that another creature makes")
        .interaction(&[ELVES])
        .battlefield(P0, &[MARVIN, ELVES, names::FOREST])
        .hand(P0, &[names::CENTAUR_COURSER])
        .actions(&[
            ME.casts(names::CENTAUR_COURSER),
            Resolve,
            ME.controls(names::CENTAUR_COURSER, 1),
            ME.tapped(MARVIN, 1),
            ME.tapped(ELVES, 1),
        ]),
    Scenario::new("an opponent's creature lends it nothing")
        .interaction(&[SORCERER, BOLT])
        .battlefield(P0, &[MARVIN, names::MOUNTAIN])
        .battlefield(P1, &[SORCERER])
        .hand(P0, &[BOLT])
        .actions(&[ME.can_activate(MARVIN, false)]),
];

/// Damage that two sources of one instruction deal to one creature at once.
pub const DEALT_AT_ONCE: &[Scenario] =
    &[
        Scenario::new("a creature dealt damage by two sources at once triggers once for all of it")
            .interaction(&[names::BOROS_RECKONER, GIANT])
            .battlefield(
                P0,
                &[BEARS, GIANT, names::FOREST, names::FOREST, names::FOREST],
            )
            .hand(P0, &[names::ALLIES_AT_LAST])
            .battlefield(P1, &[names::BOROS_RECKONER])
            .actions(&[
                ME.casts(names::ALLIES_AT_LAST),
                ME.target_count(2),
                ME.targets(BEARS),
                THEM.targets_player(ME),
                stack(1),
                Resolve,
                ME.life(15),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RESCUE, HEXPROOF_ON_THE_TURN_IT_ENTERED),
    (WOUND, ENCHANTED_PLAYER),
    (NOWHERE, TARGETS_DESPITE_HEXPROOF),
    (NOWHERE, WARD_THAT_DOESNT_TRIGGER),
    (MARVIN, ABILITIES_OF_OTHER_CREATURES),
    (names::ALLIES_AT_LAST, DEALT_AT_ONCE),
];
