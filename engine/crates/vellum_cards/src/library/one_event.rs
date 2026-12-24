//! Abilities that trigger once when "one or more" permanents become tapped, or creatures are
//! dealt excess damage, at the same time (see [CR 603.2c]): "An ability triggers only once each
//! time its trigger event occurs."
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::prelude::Action;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, tokens};

const PILGRIMAGE: &str = names::DEEPROOT_PILGRIMAGE;
/// A 1/1 Merfolk with no abilities.
const MERFOLK: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;
const TOKEN: &str = "Merfolk Token";
/// "{T}: Add {C}", a Merfolk creature.
const SCRYER: &str = names::SEA_SCRYER;
/// A Vehicle with crew 2, its third ability.
const VEHICLE: &str = names::MAGMATIC_GALLEON;

const TAPPED: &[Scenario] = &[
    Scenario::new("two Merfolk attacking together make one token")
        .battlefield(P0, &[PILGRIMAGE, MERFOLK, MERFOLK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MERFOLK),
            ME.attacks_with(MERFOLK),
            stack(1),
            Resolve,
            ME.controls(TOKEN, 1),
        ]),
    Scenario::new("each of two Pilgrimages triggers once for two Merfolk attacking together")
        .battlefield(P0, &[PILGRIMAGE, PILGRIMAGE, MERFOLK, MERFOLK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MERFOLK),
            ME.attacks_with(MERFOLK),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(TOKEN, 2),
        ]),
    Scenario::new("one instruction that taps two Merfolk makes one token")
        .interaction(&[names::FROST_BREATH])
        .battlefield(
            P0,
            &[
                PILGRIMAGE,
                MERFOLK,
                MERFOLK,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::FROST_BREATH])
        .actions(&[
            ME.casts(names::FROST_BREATH),
            ME.target_count(2),
            Resolve,
            ME.tapped(MERFOLK, 2),
            stack(1),
            Resolve,
            ME.controls(TOKEN, 1),
        ]),
    Scenario::new("two Merfolk that crew one Vehicle make one token")
        .interaction(&[VEHICLE])
        .battlefield(P0, &[PILGRIMAGE, MERFOLK, MERFOLK, VEHICLE])
        .actions(&[
            ME.activates(VEHICLE, 2),
            ME.tapped(MERFOLK, 2),
            stack(2),
            Resolve,
            ME.controls(TOKEN, 1),
        ]),
    // Each mana ability is activated and paid for by itself.
    Scenario::new("two Merfolk tapped for mana one after the other make two tokens")
        .interaction(&[SCRYER, names::MIND_STONE])
        .battlefield(P0, &[PILGRIMAGE, SCRYER, SCRYER])
        .hand(P0, &[names::MIND_STONE])
        .actions(&[
            ME.casts(names::MIND_STONE),
            ME.tapped(SCRYER, 2),
            stack(3),
            Resolve,
            Resolve,
            ME.controls(TOKEN, 2),
        ]),
    // Conspire taps two as one cost (see CR 702.78a), after a mana ability tapped a third.
    Scenario::new("a Merfolk tapped for mana and two tapped for conspire make two tokens")
        .interaction(&[SCRYER, names::GHASTLY_DISCOVERY])
        .battlefield(
            P0,
            &[
                PILGRIMAGE,
                SCRYER,
                MERFOLK,
                MERFOLK,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::GHASTLY_DISCOVERY])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::GHASTLY_DISCOVERY,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.tapped(MERFOLK, 2),
            ME.tapped(SCRYER, 1),
            // Conspire's trigger goes on the stack first, so the tokens come first.
            ME.chooses(DecisionKind::TriggerOrder, names::GHASTLY_DISCOVERY),
            stack(4),
            Resolve,
            Resolve,
            ME.controls(TOKEN, 2),
        ]),
    Scenario::new("a Merfolk token and an opponent's Merfolk that become tapped make nothing")
        .interaction(&[names::FROST_BREATH])
        .permanents(
            P0,
            &[
                Permanent::new(PILGRIMAGE),
                Permanent::token(TOKEN),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .battlefield(P1, &[MERFOLK])
        .hand(P0, &[names::FROST_BREATH])
        .actions(&[
            ME.casts(names::FROST_BREATH),
            ME.target_count(2),
            ME.targets(TOKEN),
            Resolve,
            THEM.tapped(MERFOLK, 1),
            ME.tapped(TOKEN, 1),
            stack(0),
            ME.controls(TOKEN, 1),
        ]),
];

const GALLEON: &str = names::MAGMATIC_GALLEON;
const TREASURE: &str = tokens::TREASURE_TOKEN;
/// A 2/2 with no abilities.
const BEARS: &str = names::BALDUVIAN_BEARS;
/// A 6/4 with no abilities.
const WURM: &str = names::CRAW_WURM;

const EXCESS: &[Scenario] = &[
    Scenario::new("two opposing creatures dealt excess damage at once make one Treasure")
        .interaction(&[names::PYROCLASM])
        .battlefield(P0, &[GALLEON, names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P1, &[MERFOLK, MERFOLK])
        .hand(P0, &[names::PYROCLASM])
        .actions(&[
            ME.casts(names::PYROCLASM),
            Resolve,
            THEM.controls(MERFOLK, 0),
            stack(1),
            Resolve,
            ME.controls(TREASURE, 1),
        ]),
    Scenario::new("exactly lethal damage, and excess damage to your own creature, make none")
        .interaction(&[names::PYROCLASM])
        .battlefield(P0, &[GALLEON, MERFOLK, names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[names::PYROCLASM])
        .actions(&[
            ME.casts(names::PYROCLASM),
            Resolve,
            THEM.controls(BEARS, 0),
            ME.controls(MERFOLK, 0),
            stack(0),
            ME.controls(TREASURE, 0),
        ]),
    Scenario::new("a fight that deals excess damage makes a Treasure")
        .interaction(&[names::PREY_UPON])
        .battlefield(P0, &[GALLEON, WURM, names::FOREST])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[names::PREY_UPON])
        .actions(&[
            ME.casts(names::PREY_UPON),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(TREASURE, 1),
        ]),
    // See CR 120.4a: "Any amount of damage greater than 1 is excess damage if the source dealing
    // that damage to a creature has deathtouch."
    Scenario::new("2 damage from a source with deathtouch is excess to a larger creature")
        .interaction(&[names::PREY_UPON, names::TYPHOID_RATS])
        .permanents(
            P0,
            &[
                Permanent::new(GALLEON),
                Permanent::new(names::TYPHOID_RATS).counters(CounterKind::PlusOne, 1),
                Permanent::new(names::FOREST),
            ],
        )
        .battlefield(P1, &[WURM])
        .hand(P0, &[names::PREY_UPON])
        .actions(&[
            ME.casts(names::PREY_UPON),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(TREASURE, 1),
        ]),
    // See CR 120.10: what "those sources together dealt" is compared with lethal damage.
    Scenario::new("deathtouch makes the damage another source deals with it excess")
        .interaction(&[names::ALLIES_AT_LAST, names::TYPHOID_RATS])
        .battlefield(
            P0,
            &[
                GALLEON,
                names::TYPHOID_RATS,
                BEARS,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[WURM])
        .hand(P0, &[names::ALLIES_AT_LAST])
        .actions(&[
            ME.casts(names::ALLIES_AT_LAST),
            ME.target_count(2),
            ME.targets(names::TYPHOID_RATS),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(TREASURE, 1),
        ]),
    Scenario::new("excess combat damage makes no Treasure")
        .battlefield(P0, &[GALLEON, WURM])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WURM),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.controls(BEARS, 0),
            ME.controls(TREASURE, 0),
        ]),
    Scenario::new("its own 5 damage to a creature with toughness 2 makes a Treasure")
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[GALLEON])
        .actions(&[
            ME.casts(GALLEON),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 0),
            stack(1),
            Resolve,
            ME.controls(TREASURE, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(PILGRIMAGE, TAPPED), (GALLEON, EXCESS)];
