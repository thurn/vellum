//! "Whenever one or more other permanents phase out" ([`vellum_card::TriggerEvent::PhasesOut`]) and
//! "that permanent phases in" of a delayed ability ([`vellum_card::KeywordEffect::PhaseIn`]).

use vellum_card::{CounterKind, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DOCTOR: &str = names::THE_WAR_DOCTOR;
const MOMENT: &str = names::THE_MOMENT;
const PANDORICA: &str = names::THE_PANDORICA;
const BEARS: &str = props::GREEN_CREATURE.card;
const CAT: &str = props::GREEN_WHITE_CREATURE.card;
/// "Up to X target creatures phase out."
const MARCH: &str = names::MARCH_OF_SWIRLING_MIST;
/// "Target artifact, creature, or land phases out."
const RIPPLE: &str = names::REALITY_RIPPLE;
/// "Destroy target artifact."
const SHATTER: &str = names::SHATTER;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// However many permanents phase out together, the ability triggers once (see [CR 603.2c]): "An
/// ability triggers only once each time its trigger event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
const PHASED_OUT: &[Scenario] = &[
    Scenario::new("Two creatures that phase out together give The War Doctor one time counter")
        .interaction(&[MARCH])
        .battlefield(P0, &[DOCTOR, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS, CAT])
        .hand(P0, &[MARCH])
        .actions(&[
            ME.casts(MARCH),
            ME.x(2),
            ME.target_count(2),
            ME.targets(BEARS),
            ME.targets(CAT),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.controls(CAT, 0),
            stack(1),
            Resolve,
            ME.counters(DOCTOR, CounterKind::Time, 1),
        ]),
    // The ruling of October 13, 2023 says that the ability won't trigger here. It is wrong (see
    // CR 603.10b): "Abilities that trigger when a permanent phases out look back in time." The
    // ability triggers, and finds no War Doctor to put a counter on as it resolves.
    Scenario::new("The War Doctor phasing out beside another creature triggers for no counter")
        .interaction(&[MARCH])
        .battlefield(P0, &[DOCTOR, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[MARCH])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(MARCH),
            ME.x(2),
            ME.target_count(2),
            // With the target count at two, the Bears are the only creature left to target.
            ME.targets(DOCTOR),
            Resolve,
            ME.controls(DOCTOR, 0),
            THEM.controls(BEARS, 0),
            stack(1),
            Resolve,
            stack(0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            ME.controls(DOCTOR, 1),
            ME.counters(DOCTOR, CounterKind::Time, 0),
        ]),
];

/// The untapped permanent waits through its controller's untap steps while The Pandorica stays
/// tapped, and phases in once the ability that triggers as it untaps or leaves resolves.
const HELD: &[Scenario] = &[
    Scenario::new("What The Pandorica holds phases in after it untaps")
        .battlefield(P0, &[PANDORICA, PLAINS, PLAINS])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(PANDORICA, 1),
            Resolve,
            THEM.controls(BEARS, 0),
            // Its controller's untap step leaves it phased out.
            advance_to(2, TurnStep::End),
            THEM.controls(BEARS, 0),
            THEM.passes(),
            // The Pandorica untaps.
            ME.done_picking(),
            advance_to(3, TurnStep::Upkeep),
            ME.tapped(PANDORICA, 0),
            THEM.controls(BEARS, 0),
            stack(1),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.tapped(BEARS, 0),
        ]),
    Scenario::new("What The Pandorica holds phases in after it leaves the battlefield")
        .interaction(&[SHATTER])
        .battlefield(P0, &[PANDORICA, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SHATTER])
        .actions(&[
            ME.activates(PANDORICA, 1),
            Resolve,
            THEM.controls(BEARS, 0),
            ME.casts(SHATTER),
            Resolve,
            ME.has(Zone::Graveyard, PANDORICA, 1),
            THEM.controls(BEARS, 0),
            stack(1),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("The Pandorica destroyed in response doesn't keep its target phased out")
        .interaction(&[SHATTER])
        .battlefield(P0, &[PANDORICA, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(PANDORICA, 1),
            ME.casts(SHATTER),
            Resolve,
            ME.has(Zone::Graveyard, PANDORICA, 1),
            Resolve,
            THEM.controls(BEARS, 0),
            advance_to(2, TurnStep::Upkeep),
            stack(0),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("What The Pandorica holds is free in the next untap step once it phases out")
        .interaction(&[RIPPLE])
        .battlefield(P0, &[PANDORICA, PLAINS, PLAINS, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[RIPPLE])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(PANDORICA, 1),
            Resolve,
            ME.casts(RIPPLE),
            ME.targets(PANDORICA),
            Resolve,
            ME.controls(PANDORICA, 0),
            // Phasing out is neither untapping nor leaving the battlefield.
            stack(0),
            advance_to(2, TurnStep::Upkeep),
            THEM.controls(BEARS, 1),
        ]),
];

/// The attack counts the time counters, and the creature it damages is exiled instead of dying.
const ATTACKS: &[Scenario] = &[
    Scenario::new("The War Doctor exiles the creature its time counters destroy")
        .permanents(P0, &[Permanent::new(DOCTOR).counters(CounterKind::Time, 2)])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.attacks_with(DOCTOR),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 0),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("The War Doctor's time counters damage a player")
        .permanents(P0, &[Permanent::new(DOCTOR).counters(CounterKind::Time, 2)])
        .actions(&[
            ME.attacks_with(DOCTOR),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
];

/// The creature is untapped, and stays phased out through its controller's untap step until The
/// Moment leaves, which phases it in at once.
const UNTIL_IT_LEAVES: &[Scenario] = &[
    Scenario::new("The Moment keeps a creature phased out until it leaves the battlefield")
        .interaction(&[SHATTER])
        .battlefield(P0, &[MOMENT, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(BEARS).tapped()])
        .hand(P0, &[SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(MOMENT, 1),
            Resolve,
            ME.controls(BEARS, 0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.controls(BEARS, 0),
            ME.casts(SHATTER),
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("The Moment destroyed in response untaps the creature and phases nothing out")
        .interaction(&[SHATTER])
        .battlefield(P0, &[MOMENT, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(BEARS).tapped()])
        .hand(P0, &[SHATTER])
        .actions(&[
            ME.activates(MOMENT, 1),
            ME.casts(SHATTER),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 0),
        ]),
];

const ELDER: &str = names::SPIKESHOT_ELDER;
const HUNTER: &str = names::ABYSSAL_HUNTER;
const GOLIATH: &str = names::HAMLETBACK_GOLIATH;
const BRANCHWALKER: &str = names::MERFOLK_BRANCHWALKER;
const WALKER: &str = names::WILDGROWTH_WALKER;
/// "Equipped creature gets +2/+0."
const BONESPLITTER: &str = names::BONESPLITTER;
/// "Creatures you control get +1/+1."
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const GIANT: &str = names::HILL_GIANT;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;

/// An ability whose source phased out in response reads the power the source last had, with the
/// Equipment that phased out with it (see [CR 113.7a]): "its last known information is used".
///
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
const POWER_OF_A_PHASED_OUT_SOURCE: &[Scenario] =
    &[
        Scenario::new(
            "Spikeshot Elder phased out in response deals damage equal to its last power",
        )
        .interaction(&[RIPPLE, BONESPLITTER])
        .battlefield(
            P0,
            &[
                ELDER,
                BONESPLITTER,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[RIPPLE])
        .actions(&[
            ME.activates(BONESPLITTER, 1),
            Resolve,
            ME.activates(ELDER, 0),
            ME.targets_player(THEM),
            ME.casts(RIPPLE),
            ME.targets(ELDER),
            Resolve,
            ME.controls(ELDER, 0),
            Resolve,
            THEM.life(17),
        ]),
    ];

/// The same of the source that a tapped creature is dealt damage by.
const DAMAGE_FROM_A_PHASED_OUT_SOURCE: &[Scenario] = &[Scenario::new(
    "Abyssal Hunter phased out in response destroys a creature with its last power",
)
.interaction(&[RIPPLE, BONESPLITTER])
.battlefield(P0, &[HUNTER, BONESPLITTER, SWAMP, ISLAND, ISLAND, ISLAND])
.battlefield(P1, &[GIANT])
.hand(P0, &[RIPPLE])
.actions(&[
    ME.activates(BONESPLITTER, 1),
    Resolve,
    ME.activates(HUNTER, 0),
    ME.targets(GIANT),
    ME.casts(RIPPLE),
    ME.targets(HUNTER),
    Resolve,
    ME.controls(HUNTER, 0),
    Resolve,
    THEM.has(Zone::Graveyard, GIANT, 1),
])];

/// "Equal to that creature's power" of a creature that phased out reads the power it last had
/// (see [CR 608.2h]): "the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const POWER_OF_A_PHASED_OUT_ENTRANT: &[Scenario] =
    &[
        Scenario::new("Hamletback Goliath counts the last power of a creature that phased out")
            .interaction(&[RIPPLE, ANTHEM])
            .battlefield(P0, &[GOLIATH, ANTHEM, FOREST, FOREST, ISLAND, ISLAND])
            .hand(P0, &[BEARS, RIPPLE])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                ME.casts(RIPPLE),
                ME.targets(BEARS),
                Resolve,
                ME.controls(BEARS, 0),
                Resolve,
                ME.yes(),
                ME.counters(GOLIATH, CounterKind::PlusOne, 3),
                ME.pt(GOLIATH, 10, 10),
            ]),
    ];

/// A phased-out permanent still explores, though it gets no counter (see [CR 701.44b]): "A
/// permanent “explores” after the process described in rule 701.44a is complete, even if some or
/// all of those actions were impossible."
///
/// [CR 701.44b]: https://yawgatog.com/resources/magic-rules/#R70144b
const EXPLORES_PHASED_OUT: &[Scenario] =
    &[
        Scenario::new("Merfolk Branchwalker phased out before its trigger resolves still explores")
            .interaction(&[RIPPLE, WALKER])
            .battlefield(P0, &[WALKER, FOREST, FOREST, ISLAND, ISLAND])
            .hand(P0, &[BRANCHWALKER, RIPPLE])
            .library(P0, &[BEARS, ISLAND, ISLAND, ISLAND])
            .library(P1, &[ISLAND; 4])
            .actions(&[
                ME.casts(BRANCHWALKER),
                Resolve,
                ME.casts(RIPPLE),
                ME.targets(BRANCHWALKER),
                Resolve,
                ME.controls(BRANCHWALKER, 0),
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, BEARS, 1),
                Resolve,
                ME.counters(WALKER, CounterKind::PlusOne, 1),
                ME.life(23),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.controls(BRANCHWALKER, 1),
                ME.counters(BRANCHWALKER, CounterKind::PlusOne, 0),
                ME.pt(BRANCHWALKER, 2, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DOCTOR, PHASED_OUT),
    (DOCTOR, ATTACKS),
    (PANDORICA, HELD),
    (MOMENT, UNTIL_IT_LEAVES),
    (ELDER, POWER_OF_A_PHASED_OUT_SOURCE),
    (HUNTER, DAMAGE_FROM_A_PHASED_OUT_SOURCE),
    (GOLIATH, POWER_OF_A_PHASED_OUT_ENTRANT),
    (BRANCHWALKER, EXPLORES_PHASED_OUT),
];
