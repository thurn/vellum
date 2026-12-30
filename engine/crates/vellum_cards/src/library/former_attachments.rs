//! What was attached to a creature that died returns to another one ([CR 400.7f], [CR 603.4]), an
//! Aura or Equipment that a player may attach to a creature or leave where it is ([CR 701.3a]), and
//! cards put onto the battlefield attached to the creature an Aura enchants ([CR 303.4i]).
//!
//! [CR 303.4i]: https://yawgatog.com/resources/magic-rules/#R3034i
//! [CR 400.7f]: https://yawgatog.com/resources/magic-rules/#R4007f
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
//! [CR 701.3a]: https://yawgatog.com/resources/magic-rules/#R7013a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

/// A 4/3: "Whenever Cass or another creature you control dies, if it was enchanted or equipped,
/// return any number of Aura cards that were attached to it from your graveyard to the battlefield
/// attached to target creature, then attach any number of Equipment that were attached to it to
/// that creature."
const CASS: &str = names::CASS_HAND_OF_VENGEANCE;
/// "For each Aura and Equipment you control, you may attach it to a creature you control."
const MANAGEMENT: &str = names::INVENTORY_MANAGEMENT;
/// "When this Aura enters, return any number of target Aura and/or Equipment cards from your
/// graveyard to the battlefield attached to enchanted creature. Enchanted creature gets +1/+1 for
/// each Aura and Equipment attached to it."
const MANTLE: &str = names::MANTLE_OF_THE_ANCIENTS;
/// "If an Equipment is put onto the battlefield this way, you may attach it to a creature you
/// control."
const SKYHUNTER: &str = names::ARMORED_SKYHUNTER;

/// An Aura that gives +1/+2.
const HOLY: &str = names::HOLY_STRENGTH;
/// A black Aura that gives +2/+1.
const UNHOLY: &str = names::UNHOLY_STRENGTH;
/// Enchant creature: it can't attack or block.
const PACIFISM: &str = names::PACIFISM;
/// Enchant land.
const GROWTH: &str = names::WILD_GROWTH;
/// "You control enchanted enchantment."
const STEAL: &str = names::STEAL_ENCHANTMENT;
/// An Equipment that gives +1/+1, with equip {1}.
const SCIMITAR: &str = props::EQUIPMENT.card;
/// A 2/2 with first strike and protection from black.
const KNIGHT: &str = names::WHITE_KNIGHT;
const KILL: &str = names::MURDER;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 2/1.
const ELK: &str = props::VANILLA.card;
const SOLDIER: &str = "Soldier Token";
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

const WITH_CASS: &[Scenario] = &[
    Scenario::new("Cass moves the Aura and the Equipment of a creature that died to another one")
        .interaction(&[HOLY, KILL])
        .hand(P0, &[HOLY, KILL])
        .battlefield(
            P0,
            &[
                CASS, BEARS, ELK, SCIMITAR, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP,
            ],
        )
        .actions(&[
            ME.casts(HOLY),
            ME.targets(BEARS),
            Resolve,
            ME.activates(SCIMITAR, 1),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 4, 5),
            ME.casts(KILL),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, HOLY, 1),
            ME.targets(ELK),
            stack(1),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(HOLY),
            ME.picks_up_to(SCIMITAR),
            ME.pt(ELK, 4, 4),
        ]),
    Scenario::new("Cass leaves the Aura and the Equipment of her own body where they are")
        .interaction(&[HOLY, KILL])
        .hand(P0, &[HOLY, KILL])
        .battlefield(
            P0,
            &[
                CASS, BEARS, ELK, SCIMITAR, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP,
            ],
        )
        .actions(&[
            ME.casts(HOLY),
            ME.targets(CASS),
            Resolve,
            ME.activates(SCIMITAR, 1),
            ME.targets(CASS),
            Resolve,
            ME.casts(KILL),
            ME.targets(CASS),
            Resolve,
            ME.targets(ELK),
            stack(1),
            Resolve,
            ME.done_picking(),
            ME.done_picking(),
            ME.pt(ELK, 2, 1),
            ME.has(Zone::Graveyard, HOLY, 1),
            ME.controls(SCIMITAR, 1),
        ]),
    Scenario::new("Cass does not trigger for herself when nothing was attached to her")
        .interaction(&[KILL])
        .hand(P0, &[KILL])
        .battlefield(P0, &[CASS, ELK, SCIMITAR, SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(KILL),
            ME.targets(CASS),
            Resolve,
            ME.has(Zone::Graveyard, CASS, 1),
            stack(0),
        ]),
    Scenario::new("Cass returns the Aura of a token that ceased to exist")
        .interaction(&[HOLY, names::RAISE_THE_ALARM, BOLT])
        .hand(P0, &[names::RAISE_THE_ALARM, HOLY, BOLT])
        .battlefield(P0, &[CASS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.casts(HOLY),
            ME.targets(SOLDIER),
            Resolve,
            ME.casts(BOLT),
            ME.targets(SOLDIER),
            Resolve,
            ME.controls(SOLDIER, 1),
            ME.targets(CASS),
            stack(1),
            Resolve,
            ME.picks_up_to(HOLY),
            ME.pt(CASS, 5, 5),
        ]),
    // Unholy Strength is black, so it could not enchant a creature with protection from black.
    Scenario::new("Cass offers no Aura that could not enchant the target")
        .interaction(&[HOLY, UNHOLY, KNIGHT, KILL])
        .hand(P0, &[HOLY, UNHOLY, KILL])
        .battlefield(
            P0,
            &[CASS, BEARS, KNIGHT, PLAINS, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .actions(&[
            ME.casts(HOLY),
            ME.targets(BEARS),
            Resolve,
            ME.casts(UNHOLY),
            ME.targets(BEARS),
            Resolve,
            ME.casts(KILL),
            ME.targets(BEARS),
            Resolve,
            ME.targets(KNIGHT),
            stack(1),
            Resolve,
            // Holy Strength, and stopping.
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(HOLY),
            ME.pt(KNIGHT, 3, 4),
            ME.has(Zone::Graveyard, UNHOLY, 1),
        ]),
    // Holy Strength is in Cass's controller's graveyard whoever controlled it, and Pacifism in its
    // owner's, which is not "your graveyard".
    Scenario::new("Cass returns an Aura an opponent had stolen, and none that an opponent owns")
        .interaction(&[HOLY, STEAL, PACIFISM, KILL])
        .hand(P0, &[HOLY, KILL])
        .hand(P1, &[STEAL, PACIFISM])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P0, &[CASS, BEARS, ELK, PLAINS, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS])
        .actions(&[
            ME.casts(HOLY),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STEAL),
            Resolve,
            THEM.controls(HOLY, 1),
            THEM.casts(PACIFISM),
            THEM.targets(BEARS),
            Resolve,
            THEM.passes(),
            ME.casts(KILL),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, PACIFISM, 1),
            ME.targets(ELK),
            stack(1),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(HOLY),
            ME.controls(HOLY, 1),
            ME.pt(ELK, 3, 3),
        ]),
];

const MAY_ATTACH: &[Scenario] = &[
    Scenario::new("Inventory Management moves an Equipment to the creature it isn't on")
        .hand(P0, &[MANAGEMENT])
        .battlefield(P0, &[SCIMITAR, BEARS, ELK, PLAINS, PLAINS, MOUNTAIN])
        .actions(&[
            ME.activates(SCIMITAR, 1),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.casts(MANAGEMENT),
            Resolve,
            // The other creature, and declining.
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(ELK),
            ME.pt(BEARS, 2, 2),
            ME.pt(ELK, 3, 2),
        ]),
    Scenario::new("Inventory Management leaves an Aura where it is when its caster declines")
        .interaction(&[HOLY])
        .hand(P0, &[HOLY, MANAGEMENT])
        .battlefield(P0, &[BEARS, ELK, PLAINS, PLAINS, MOUNTAIN])
        .actions(&[
            ME.casts(HOLY),
            ME.targets(BEARS),
            Resolve,
            ME.casts(MANAGEMENT),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.done_picking(),
            ME.pt(BEARS, 3, 4),
            ME.pt(ELK, 2, 1),
        ]),
    Scenario::new("Inventory Management offers an Aura no creature that it can't enchant")
        .interaction(&[UNHOLY, GROWTH, KNIGHT])
        .hand(P0, &[UNHOLY, GROWTH, MANAGEMENT])
        .battlefield(
            P0,
            &[BEARS, ELK, KNIGHT, PLAINS, SWAMP, MOUNTAIN, names::FOREST],
        )
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(SWAMP),
            Resolve,
            ME.casts(UNHOLY),
            ME.targets(BEARS),
            Resolve,
            ME.casts(MANAGEMENT),
            Resolve,
            // Only the Elk, and declining: the Knight has protection from black, and Wild Growth,
            // which enchants a land, is not asked about.
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(ELK),
            ME.pt(ELK, 4, 2),
            ME.pt(BEARS, 2, 2),
            ME.controls(GROWTH, 1),
        ]),
];

/// "You may attach it to a creature you control" can be declined.
const DECLINED: &[Scenario] =
    &[
        Scenario::new("Armored Skyhunter's controller leaves the Equipment unattached")
            .battlefield(P0, &[SKYHUNTER])
            .library(P0, &[ISLAND, ISLAND, SCIMITAR, ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SKYHUNTER),
                ME.yes(),
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.done_picking(),
                ME.controls(SCIMITAR, 1),
                ME.pt(SKYHUNTER, 3, 3),
            ]),
    ];

const TO_ENCHANTED: &[Scenario] = &[
    // The Mantle, Holy Strength and the Scimitar give +3/+3 between them, and the last two
    // +2/+3 of their own.
    Scenario::new("Mantle of the Ancients returns an Aura and an Equipment to its creature")
        .interaction(&[HOLY])
        .hand(P0, &[MANTLE])
        .graveyard(P0, &[HOLY, SCIMITAR])
        .battlefield(P0, &[BEARS, ELK, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.casts(MANTLE),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.target_count(2),
            ME.targets(HOLY),
            stack(1),
            Resolve,
            ME.pt(BEARS, 7, 8),
        ]),
    Scenario::new("An Aura that can't enchant the Mantle's creature stays in the graveyard")
        .interaction(&[UNHOLY, HOLY, KNIGHT])
        .hand(P0, &[MANTLE])
        .graveyard(P0, &[HOLY, UNHOLY])
        .battlefield(P0, &[KNIGHT, ELK, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.casts(MANTLE),
            ME.targets(KNIGHT),
            Resolve,
            ME.target_count(2),
            ME.targets(HOLY),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, UNHOLY, 1),
            ME.pt(KNIGHT, 5, 6),
        ]),
    // "The last permanent it was attached to before leaving the battlefield is the 'enchanted
    // creature'" (ruling of 2021-07-23).
    Scenario::new("The Mantle's cards return to the creature it enchanted before it was destroyed")
        .interaction(&[HOLY, names::DISENCHANT])
        .hand(P0, &[MANTLE])
        .hand(P1, &[names::DISENCHANT])
        .graveyard(P0, &[HOLY])
        .battlefield(P0, &[BEARS, ELK, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(MANTLE),
            ME.targets(BEARS),
            Resolve,
            ME.target_count(1),
            stack(1),
            THEM.casts(names::DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, MANTLE, 1),
            ME.controls(HOLY, 1),
            ME.pt(BEARS, 3, 4),
        ]),
];

/// The scenarios by the card that has the effect.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CASS, WITH_CASS),
    (MANAGEMENT, MAY_ATTACH),
    (SKYHUNTER, DECLINED),
    (MANTLE, TO_ENCHANTED),
];
