//! Several counters moved at once ([`vellum_card::CounterEffect::MoveOneOfEachMissingCounter`],
//! [`vellum_card::CounterEffect::MoveSomeCounters`]), and creature types noted for a permanent
//! ([`vellum_card::ChoiceEffect::NoteUnnotedCreatureType`]) with the delayed ability that waits
//! for a spell of that type.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to, stack};

use crate::{names, props};

const RIVER: &str = names::GOLDBERRY_RIVER_DAUGHTER;
const LIST: &str = names::LONG_LIST_OF_THE_ENTS;
const GROWTH: &str = names::BATTLEGROWTH;
const SCALES: &str = names::HARDENED_SCALES;
const UNSUMMON: &str = names::UNSUMMON;
const ELVES: &str = names::LLANOWAR_ELVES;
const MORE_ELVES: &str = names::FYNDHORN_ELVES;
const CHANGELING: &str = names::MOTHDUST_CHANGELING;
const PROGRESS: &str = names::STEADY_PROGRESS;
const DISENCHANT: &str = names::DISENCHANT;
const BEARS: &str = props::GREEN_CREATURE.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const CHARGE: CounterKind = CounterKind::Charge;
const PLUS: CounterKind = CounterKind::PlusOne;

/// Moving counters ([CR 122.5]): "it means to remove that counter from the object it’s currently
/// on and put it onto a second object."
///
/// [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
const MOVED: &[Scenario] = &[
    Scenario::new("Goldberry takes one counter of each kind it has none of")
        .interaction(&[GROWTH])
        .permanents(P0, &[Permanent::new(BEARS).counters(CHARGE, 2)])
        .battlefield(P0, &[RIVER, FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.activates(RIVER, 0),
            ME.targets(BEARS),
            Resolve,
            ME.counters(RIVER, CHARGE, 1),
            ME.counters(RIVER, PLUS, 1),
            ME.counters(BEARS, CHARGE, 1),
            ME.counters(BEARS, PLUS, 0),
        ]),
    Scenario::new("Goldberry leaves the kinds of counter it already has")
        .interaction(&[GROWTH])
        .permanents(
            P0,
            &[
                Permanent::new(RIVER).counters(CHARGE, 1),
                Permanent::new(BEARS).counters(CHARGE, 2),
            ],
        )
        .battlefield(P0, &[FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.activates(RIVER, 0),
            ME.targets(BEARS),
            Resolve,
            ME.counters(RIVER, CHARGE, 1),
            ME.counters(RIVER, PLUS, 1),
            ME.counters(BEARS, CHARGE, 2),
            ME.counters(BEARS, PLUS, 0),
        ]),
    Scenario::new("Goldberry moves the counters its controller chooses and draws a card")
        .interaction(&[GROWTH])
        .permanents(P0, &[Permanent::new(RIVER).counters(CHARGE, 2)])
        .battlefield(P0, &[BEARS, FOREST, ISLAND])
        .hand(P0, &[GROWTH])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(RIVER),
            Resolve,
            ME.activates(RIVER, 1),
            ME.targets(BEARS),
            Resolve,
            // The first counter has to move, so there is no way to stop yet.
            ME.deciding(DecisionKind::Mode, 2),
            ME.removes_counter(CHARGE),
            ME.deciding(DecisionKind::Mode, 3),
            ME.removes_counter(PLUS),
            ME.deciding(DecisionKind::Mode, 2),
            ME.stops_removing(),
            ME.counters(RIVER, CHARGE, 1),
            ME.counters(RIVER, PLUS, 0),
            ME.counters(BEARS, CHARGE, 1),
            ME.counters(BEARS, PLUS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Goldberry's only counter moves without a question")
        .permanents(P0, &[Permanent::new(RIVER).counters(PLUS, 1)])
        .battlefield(P0, &[BEARS, ISLAND])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.activates(RIVER, 1),
            ME.targets(BEARS),
            Resolve,
            ME.counters(RIVER, PLUS, 0),
            ME.counters(BEARS, PLUS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Goldberry with no counter to move draws nothing")
        .battlefield(P0, &[RIVER, BEARS, ISLAND])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.activates(RIVER, 1),
            ME.targets(BEARS),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
        ]),
    // The counters of one kind are put on the creature together, so one more joins them all.
    Scenario::new("Hardened Scales adds one counter to all those Goldberry moves")
        .interaction(&[SCALES])
        .permanents(P0, &[Permanent::new(RIVER).counters(PLUS, 2)])
        .battlefield(P0, &[BEARS, ISLAND, SCALES])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.activates(RIVER, 1),
            ME.targets(BEARS),
            Resolve,
            ME.removes_counter(PLUS),
            ME.counters(RIVER, PLUS, 0),
            ME.counters(BEARS, PLUS, 3),
        ]),
    Scenario::new("Goldberry returned to hand has no counters left to move")
        .interaction(&[UNSUMMON])
        .permanents(P0, &[Permanent::new(RIVER).counters(PLUS, 2)])
        .battlefield(P0, &[BEARS, ISLAND, ISLAND])
        .hand(P0, &[UNSUMMON])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.activates(RIVER, 1),
            ME.targets(BEARS),
            ME.casts(UNSUMMON),
            ME.targets(RIVER),
            Resolve,
            Resolve,
            ME.counters(BEARS, PLUS, 0),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "Note a creature type that hasn't been noted for this Saga. When you next cast a creature
/// spell of that type this turn, that creature enters with an additional +1/+1 counter on it"
/// (see [CR 603.7b]): "A delayed triggered ability will trigger only once—the next time its
/// trigger event occurs".
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
const NOTED: &[Scenario] = &[
    Scenario::new("Only the next creature spell of the noted type gets the counter")
        .interaction(&[ELVES, MORE_ELVES])
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[LIST, BEARS, ELVES, MORE_ELVES])
        .actions(&[
            ME.casts(LIST),
            Resolve,
            Resolve,
            ME.chooses_named("Elf"),
            ME.casts(BEARS),
            stack(1),
            Resolve,
            ME.counters(BEARS, PLUS, 0),
            ME.casts(ELVES),
            stack(2),
            Resolve,
            Resolve,
            ME.counters(ELVES, PLUS, 1),
            ME.casts(MORE_ELVES),
            stack(1),
            Resolve,
            ME.counters(MORE_ELVES, PLUS, 0),
        ]),
    // A changeling is every creature type (see CR 702.73a), one that no other card names included.
    Scenario::new("A changeling is a creature of any noted type")
        .interaction(&[CHANGELING])
        .battlefield(P0, &[BEARS, FOREST, ISLAND])
        .hand(P0, &[LIST, CHANGELING])
        .actions(&[
            ME.casts(LIST),
            Resolve,
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.casts(CHANGELING),
            Resolve,
            Resolve,
            ME.counters(CHANGELING, PLUS, 1),
        ]),
    Scenario::new("A later chapter can't note the same type, and the turn ends the wait")
        .interaction(&[ELVES])
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[LIST, ELVES])
        .library(P0, &[FOREST; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(LIST),
            Resolve,
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 3),
            ME.chooses_named("Elf"),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses_named("Druid"),
            // The Elf of two turns ago is no longer waited for.
            ME.casts(ELVES),
            stack(2),
            Resolve,
            Resolve,
            ME.counters(ELVES, PLUS, 1),
        ]),
    // Both chapters wait while the Saga leaves, and each still notes a type of its own. The
    // Battlegrowth in hand keeps its player asked before each ability resolves.
    Scenario::new("Two chapters of a destroyed Saga note different types")
        .interaction(&[ELVES, PROGRESS, DISENCHANT, GROWTH])
        .battlefield(
            P0,
            &[
                BEARS, FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[LIST, ELVES, PROGRESS, DISENCHANT, GROWTH])
        .library(P0, &[FOREST; 4])
        .actions(&[
            ME.casts(LIST),
            Resolve,
            ME.casts(PROGRESS),
            Resolve,
            ME.picks_up_to(LIST),
            stack(2),
            ME.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, LIST, 1),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 4),
            ME.chooses_named("Elf"),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 3),
            ME.chooses_named("Druid"),
            ME.casts(ELVES),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.counters(ELVES, PLUS, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(RIVER, MOVED), (LIST, NOTED)];
