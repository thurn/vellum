//! Scenarios for abilities that one permanent or spell gives others: mentor and equip to and from
//! Equipment, a Clue's ability to every artifact, afterlife and persist until end of turn, and the
//! unleash and exploit that a creature has as it enters.

use vellum_card::{CounterKind, ManaColor, Subtype, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::tokens::{CLUE_TOKEN, SPIRIT_TOKEN, TREASURE_TOKEN};
use crate::{names, props};

const AEGIS: &str = names::AEGIS_OF_THE_LEGION;
const INSURANCE: &str = names::AFTERLIFE_INSURANCE;
const PEACOCK: &str = names::SENATOR_PEACOCK;
const PROOF: &str = names::ARMED_WITH_PROOF;
const TESAK: &str = names::TESAK_JUDITHS_HELLHOUND;
const SERGEANT: &str = names::DUSK_LEGION_SERGEANT;
const BUCCANEER: &str = names::GEMCUTTER_BUCCANEER;
/// A Pirate with no ability that acts as it enters.
const PIRATE: &str = names::CLOUD_PIRATES;
const WU: &str = names::HENRY_WU_INGEN_GENETICIST;

const BEAR: &str = props::VANILLA.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ELVES: &str = names::LLANOWAR_ELVES;
const GIANT: &str = names::HILL_GIANT;
const HUMAN: &str = names::ELITE_VANGUARD;
const DOG: &str = names::ABZAN_DEVOTEE;
const SCIMITAR: &str = names::LEONIN_SCIMITAR;
const DISENCHANT: &str = names::DISENCHANT;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const BOLT: &str = names::LIGHTNING_BOLT;
const TREASON: &str = names::ACT_OF_TREASON;

/// "Whenever equipped creature mentors a creature, put a shield counter on that creature"
/// ([`vellum_card::TriggerEvent::Mentors`]).
const MENTORS: &[Scenario] = &[
    Scenario::new("Aegis of the Legion shields the creature that its wearer mentors")
        .battlefield(P0, &[AEGIS, WOLF, BEAR, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(AEGIS, 2),
            ME.targets(WOLF),
            Resolve,
            ME.pt(WOLF, 4, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ME.attacks_with(BEAR),
            Resolve,
            ME.counters(BEAR, CounterKind::PlusOne, 1),
            ME.counters(BEAR, CounterKind::Shield, 0),
            stack(1),
            Resolve,
            ME.counters(BEAR, CounterKind::Shield, 1),
            ME.counters(WOLF, CounterKind::Shield, 0),
        ]),
    // Its ruling: "If it became unattached from a creature before a mentor ability of that
    // creature resolves, Aegis of the Legion's last ability won't trigger".
    Scenario::new("A destroyed Aegis of the Legion shields nothing as the mentor ability resolves")
        .interaction(&[DISENCHANT])
        .battlefield(P0, &[AEGIS, WOLF, BEAR, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.activates(AEGIS, 2),
            ME.targets(WOLF),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(WOLF),
            ME.attacks_with(BEAR),
            THEM.casts(DISENCHANT),
            Resolve,
            // Nobody can respond any more, so the mentor ability has resolved too.
            ME.has(Zone::Graveyard, AEGIS, 1),
            ME.counters(BEAR, CounterKind::PlusOne, 1),
            stack(0),
            ME.counters(BEAR, CounterKind::Shield, 0),
        ]),
    Scenario::new("Aegis of the Legion sees its wearer mentor for the player who took it")
        .interaction(&[TREASON])
        .battlefield(P0, &[AEGIS, WOLF, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[BEAR, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[TREASON])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.activates(AEGIS, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(TREASON),
            THEM.targets(WOLF),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(WOLF),
            THEM.attacks_with(BEAR),
            Resolve,
            THEM.counters(BEAR, CounterKind::PlusOne, 1),
            stack(1),
            Resolve,
            THEM.counters(BEAR, CounterKind::Shield, 1),
        ]),
];

/// "Artifacts you control are Clues in addition to their other types and have [ability]."
const ARTIFACTS_ARE_CLUES: &[Scenario] = &[
    Scenario::new("Senator Peacock lets its controller sacrifice an Equipment as a Clue")
        .battlefield(P0, &[PEACOCK, SCIMITAR, BEAR, ISLAND, ISLAND])
        .battlefield(P1, &[SCIMITAR, WOLF])
        .library(P0, &[PLAINS; 2])
        .actions(&[
            ME.has_subtype(SCIMITAR, Subtype::Clue, true),
            ME.has_subtype(SCIMITAR, Subtype::Equipment, true),
            THEM.has_subtype(SCIMITAR, Subtype::Clue, false),
            ME.activates_granted(SCIMITAR, 0),
            ME.targets(BEAR),
            stack(2),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEAR),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("Senator Peacock leaves the artifacts of two opponents as they are")
        .seats(3)
        .battlefield(P0, &[PEACOCK, SCIMITAR])
        .battlefield(P1, &[SCIMITAR])
        .battlefield(P2, &[SCIMITAR])
        .actions(&[
            ME.has_subtype(SCIMITAR, Subtype::Clue, true),
            THEM.has_subtype(SCIMITAR, Subtype::Clue, false),
            Player(P2).has_subtype(SCIMITAR, Subtype::Clue, false),
        ]),
];

/// "Clues you control are Equipment in addition to their other types and have "Equipped creature
/// gets +2/+0" and equip {2}."
const CLUES_ARE_EQUIPMENT: &[Scenario] = &[
    Scenario::new("A Clue equipped with Armed with Proof falls off as the enchantment leaves")
        .interaction(&[DISENCHANT])
        .hand(P0, &[PROOF, DISENCHANT])
        .battlefield(
            P0,
            &[BEAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .actions(&[
            ME.casts(PROOF),
            Resolve,
            Resolve,
            ME.controls(CLUE_TOKEN, 2),
            ME.has_subtype(CLUE_TOKEN, Subtype::Equipment, true),
            ME.activates_granted(CLUE_TOKEN, 1),
            Resolve,
            ME.pt(BEAR, 4, 1),
            ME.casts(DISENCHANT),
            ME.targets(PROOF),
            Resolve,
            ME.pt(BEAR, 2, 1),
            ME.controls(CLUE_TOKEN, 2),
            ME.has_subtype(CLUE_TOKEN, Subtype::Equipment, false),
        ]),
    // Its ruling: "creatures equipped with Clue Equipment will get +2/+0 for each Armed with
    // Proof you control. The equip cost is still {2}."
    Scenario::new("Two Armed with Proofs each give a Clue's wearer +2/+0")
        .battlefield(P0, &[PROOF, PROOF, BEAR, PLAINS, PLAINS])
        .permanents(P0, &[Permanent::token(CLUE_TOKEN)])
        .actions(&[
            ME.activates_granted(CLUE_TOKEN, 1),
            Resolve,
            ME.pt(BEAR, 6, 1),
        ]),
    Scenario::new("An Equipment that is a Clue keeps its own equip beside Armed with Proof's")
        .interaction(&[PEACOCK])
        .battlefield(P0, &[PROOF, PEACOCK, SCIMITAR, BEAR, PLAINS])
        .actions(&[
            ME.activates(SCIMITAR, 1),
            ME.targets(BEAR),
            Resolve,
            ME.pt(BEAR, 5, 2),
        ]),
];

/// "Treasures you control are Equipment in addition to their other types and have "Equipped
/// creature gets +2/+0," equip Pirate {1}, and equip {3}."
const TREASURES_ARE_EQUIPMENT: &[Scenario] = &[
    Scenario::new("Gemcutter Buccaneer's Treasure equips a Pirate for less than another creature")
        .battlefield(
            P0,
            &[BUCCANEER, BEAR, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .permanents(P0, &[Permanent::token(TREASURE_TOKEN)])
        .actions(&[
            ME.activates_granted(TREASURE_TOKEN, 1),
            Resolve,
            ME.pt(BUCCANEER, 3, 3),
            ME.activates_granted(TREASURE_TOKEN, 2),
            ME.targets(BEAR),
            Resolve,
            ME.pt(BUCCANEER, 1, 3),
            ME.pt(BEAR, 4, 1),
            ME.controls(TREASURE_TOKEN, 1),
        ]),
    Scenario::new("Gemcutter Buccaneer makes a tapped Treasure for itself and another Pirate")
        .interaction(&[PIRATE])
        .hand(P0, &[BUCCANEER, PIRATE])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND])
        .actions(&[
            ME.casts(BUCCANEER),
            Resolve,
            Resolve,
            ME.tapped(TREASURE_TOKEN, 1),
            ME.casts(PIRATE),
            Resolve,
            Resolve,
            ME.tapped(TREASURE_TOKEN, 2),
        ]),
];

/// "Creatures you control gain afterlife 1 until end of turn."
const GAINS_AFTERLIFE: &[Scenario] = &[
    Scenario::new("Afterlife Insurance leaves a Spirit for a creature that dies this turn")
        .interaction(&[BOLT])
        .hand(P0, &[INSURANCE, BOLT])
        .battlefield(P0, &[BEAR, PLAINS, PLAINS, MOUNTAIN])
        .library(P0, &[ISLAND; 2])
        .actions(&[
            ME.casts(INSURANCE),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            Resolve,
            ME.token_pt(SPIRIT_TOKEN, 1, 1),
        ]),
    // The creatures it affects are set as it resolves (see CR 611.2c).
    Scenario::new("Afterlife Insurance gives nothing to a creature that enters later")
        .interaction(&[BOLT, ELVES])
        .hand(P0, &[INSURANCE, ELVES, BOLT])
        .battlefield(P0, &[BEAR, PLAINS, PLAINS, MOUNTAIN, names::FOREST])
        .library(P0, &[ISLAND; 2])
        .actions(&[
            ME.casts(INSURANCE),
            Resolve,
            ME.casts(ELVES),
            Resolve,
            ME.casts(BOLT),
            ME.targets(ELVES),
            Resolve,
            stack(0),
            ME.controls(SPIRIT_TOKEN, 0),
        ]),
];

/// "Each nontoken Vampire creature you control gains persist until end of turn."
const GAINS_PERSIST: &[Scenario] =
    &[
        Scenario::new("Dusk Legion Sergeant's persist returns another Vampire once")
            .interaction(&[BOLT])
            .hand(P0, &[BOLT, BOLT])
            .battlefield(
                P0,
                &[
                    SERGEANT, SERGEANT, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .actions(&[
                ME.activates(SERGEANT, 0),
                Resolve,
                ME.casts(BOLT),
                ME.targets(SERGEANT),
                Resolve,
                Resolve,
                ME.controls(SERGEANT, 1),
                ME.counters(SERGEANT, CounterKind::MinusOne, 1),
                // It is a new object without the ability (see CR 400.7).
                ME.casts(BOLT),
                ME.targets(SERGEANT),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, SERGEANT, 2),
            ]),
    ];

/// "Other Dogs you control have unleash."
const DOGS_HAVE_UNLEASH: &[Scenario] = &[
    Scenario::new("Tesak lets another Dog enter with a counter, attack at once and count for mana")
        .interaction(&[DOG])
        .hand(P0, &[DOG])
        .battlefield(P0, &[TESAK, SWAMP, SWAMP])
        .actions(&[
            ME.casts(DOG),
            Resolve,
            ME.yes(),
            ME.counters(DOG, CounterKind::PlusOne, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DOG),
            ME.attacks_with(TESAK),
            Resolve,
            ME.mana(ManaColor::Red, 2),
        ]),
    Scenario::new("A Dog that took Tesak's unleash counter can't block")
        .interaction(&[DOG])
        .hand(P0, &[DOG])
        .battlefield(P0, &[TESAK, SWAMP, SWAMP])
        .battlefield(P1, &[GIANT])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.casts(DOG),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            // Tesak has no counter, so it alone may block.
            ME.deciding(DecisionKind::Blocker, 2),
        ]),
    Scenario::new("A Dog that declines Tesak's unleash counter may block")
        .interaction(&[DOG])
        .hand(P0, &[DOG])
        .battlefield(P0, &[TESAK, SWAMP, SWAMP])
        .battlefield(P1, &[GIANT])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.casts(DOG),
            Resolve,
            ME.no(),
            ME.counters(DOG, CounterKind::PlusOne, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            ME.deciding(DecisionKind::Blocker, 3),
        ]),
];

/// "[This] and other Human creatures you control have exploit. Whenever a creature you control
/// exploits a non-Human creature, draw a card. If the exploited creature had power 3 or greater,
/// create a Treasure token."
const HUMANS_HAVE_EXPLOIT: &[Scenario] = &[
    Scenario::new("Henry Wu reads the power that the exploited creature had with its counter")
        .hand(P0, &[HUMAN])
        .battlefield(P0, &[WU, PLAINS])
        .permanents(
            P0,
            &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
        )
        .library(P0, &[ISLAND; 2])
        .actions(&[
            ME.casts(HUMAN),
            Resolve,
            Resolve,
            ME.picks_up_to(BEAR),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(TREASURE_TOKEN, 1),
        ]),
    Scenario::new("Henry Wu exploits a creature with power 2 for a card and no Treasure")
        .hand(P0, &[WU])
        .battlefield(P0, &[BEAR, SWAMP, ISLAND, names::FOREST])
        .library(P0, &[ISLAND; 2])
        .actions(&[
            ME.casts(WU),
            Resolve,
            Resolve,
            ME.picks_up_to(BEAR),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(TREASURE_TOKEN, 0),
        ]),
    Scenario::new("Henry Wu gives nothing for an exploited Human")
        .hand(P0, &[HUMAN])
        .battlefield(P0, &[WU, PLAINS])
        .library(P0, &[ISLAND; 2])
        .actions(&[
            ME.casts(HUMAN),
            Resolve,
            Resolve,
            ME.picks_up_to(HUMAN),
            stack(0),
            ME.has(Zone::Graveyard, HUMAN, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AEGIS, MENTORS),
    (PEACOCK, ARTIFACTS_ARE_CLUES),
    (PROOF, CLUES_ARE_EQUIPMENT),
    (BUCCANEER, TREASURES_ARE_EQUIPMENT),
    (INSURANCE, GAINS_AFTERLIFE),
    (SERGEANT, GAINS_PERSIST),
    (TESAK, DOGS_HAVE_UNLEASH),
    (WU, HUMANS_HAVE_EXPLOIT),
];
