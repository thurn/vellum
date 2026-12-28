//! Rules-library scenarios for permissions to cast creature spells from a graveyard or the top of a
//! library, and for what a permanent remembers of its sneak cost (CR 702.190a, CR 601.3, CR 400.7).

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const TEEN: &str = names::NINJA_TEEN;
const LEONARDO: &str = names::LEONARDO_SEWER_SAMURAI;
const MIKEY: &str = names::MIKEY_DON_PARTY_PLANNERS;
const KARAI: &str = names::KARAI_FUTURE_OF_THE_FOOT;
const TURNCOAT: &str = names::TURNCOAT_KUNOICHI;
/// A 1/3 for {1}{B} with "Sneak {B}".
const SPLINTER: &str = names::SPLINTER_HAMATO_YOSHI;
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 2/1 for {1}{U}.
const ELK: &str = props::VANILLA.card;
/// A 0/2 for {0}.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;

/// The sneak cost a card prints as its one casting option.
const PRINTED: Castings = Castings::only(0);
/// The sneak cost that Ninja Teen gives a card in a graveyard.
const GIVEN: Castings = Castings::NONE.with_keyed(0);

/// Player 0 casts `card` for `costs`.
const fn casts_for(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Whether player 0 is offered a cast of `card` from `zone`.
const fn castable(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

/// How many counters of `kind` player 0's permanent named `card` has.
const fn counters(card: &'static str, kind: CounterKind, count: u8) -> Action {
    Action::assert(Assertion::Counters {
        player: P0,
        card,
        kind,
        count,
    })
}

/// Ninja Teen gives a creature card in a graveyard a sneak cost, which only the declare blockers step
/// lets its player pay, and never a cast for the card's own mana cost.
const FROM_THE_GRAVEYARD: &[Scenario] = &[
    Scenario::new("A creature card in a graveyard is cast only for the sneak it is given")
        .battlefield(
            P0,
            &[
                TEEN, BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, ISLAND, ISLAND,
            ],
        )
        .graveyard(P0, &[ELK])
        .actions(&[
            ME.activates(TEEN, 1),
            Resolve,
            ME.activates(TEEN, 3),
            Resolve,
            castable(Zone::Graveyard, ELK, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            castable(Zone::Graveyard, ELK, false),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
            castable(Zone::Graveyard, ELK, true),
            casts_for(ELK, GIVEN),
            ME.has(Zone::Hand, BEARS, 1),
            // Ninja Teen's first ability, as the Bears left, and then the spell.
            Resolve,
            THEM.life(19),
            Resolve,
            ME.attacking(ELK, 1),
            ME.pt(ELK, 3, 1),
        ]),
    Scenario::new("A creature card that prints sneak is cast from a graveyard for either cost")
        .interaction(&[SPLINTER])
        .battlefield(
            P0,
            &[TEEN, BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .graveyard(P0, &[SPLINTER])
        .actions(&[
            ME.activates(TEEN, 1),
            Resolve,
            ME.activates(TEEN, 3),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
            // Pass, the printed {B} and the given {3}{B}.
            ME.deciding(DecisionKind::Priority, 3),
            casts_for(SPLINTER, PRINTED),
            Resolve,
            Resolve,
            ME.tapped(SWAMP, 4),
            ME.attacking(SPLINTER, 1),
        ]),
    Scenario::new("Before level 3, Ninja Teen lets no card be cast from a graveyard")
        .interaction(&[SPLINTER])
        .battlefield(P0, &[TEEN, BEARS, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[SPLINTER])
        .actions(&[
            ME.activates(TEEN, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
            castable(Zone::Graveyard, SPLINTER, false),
        ]),
];

/// Leonardo lets his controller cast any number of creature spells with power or toughness 1 or less
/// on their own turn, and each enters with a finality counter.
const SMALL_CREATURES: &[Scenario] = &[
    Scenario::new("Leonardo lets small creatures be cast from a graveyard, one after another")
        .battlefield(P0, &[LEONARDO, ISLAND, ISLAND, FOREST, FOREST])
        .graveyard(P0, &[THOPTER, ELK, BEARS])
        .actions(&[
            // Power 0, and then toughness 1 with power 2.
            ME.casts(THOPTER),
            Resolve,
            counters(THOPTER, CounterKind::Finality, 1),
            castable(Zone::Graveyard, BEARS, false),
            ME.casts(ELK),
            Resolve,
            counters(ELK, CounterKind::Finality, 1),
        ]),
    Scenario::new("Leonardo's counter is only for a spell cast from a graveyard")
        .battlefield(P0, &[LEONARDO])
        .hand(P0, &[THOPTER])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            counters(THOPTER, CounterKind::Finality, 0),
        ]),
];

/// Mikey & Don's counter is for a creature cast with their permission, not for one cast from a hand
/// or with another permission to cast from the top of a library.
const TOP_WITH_A_COUNTER: &[Scenario] = &[
    Scenario::new(
        "A creature cast from the top of a library with Mikey & Don enters with a counter",
    )
    .interaction(&[SPLINTER])
    .battlefield(P0, &[MIKEY, SWAMP, SWAMP, FOREST, FOREST])
    .hand(P0, &[THOPTER])
    .library(P0, &[SPLINTER, ISLAND, BEARS])
    .actions(&[
        ME.casts(SPLINTER),
        Resolve,
        counters(SPLINTER, CounterKind::PlusOne, 1),
        ME.pt(SPLINTER, 2, 4),
        ME.plays(ISLAND),
        castable(Zone::Library, BEARS, false),
    ]),
    Scenario::new(
        "A creature cast from the top with another permission enters without the counter",
    )
    .interaction(&[names::VIZIER_OF_THE_MENAGERIE])
    .battlefield(P0, &[MIKEY, names::VIZIER_OF_THE_MENAGERIE, FOREST, FOREST])
    .library(P0, &[BEARS, ISLAND])
    .actions(&[
        ME.casts(BEARS),
        Resolve,
        counters(BEARS, CounterKind::PlusOne, 0),
    ]),
    Scenario::new("A creature cast from a hand gets no counter from Mikey & Don")
        .interaction(&[SPLINTER])
        .battlefield(P0, &[MIKEY, SWAMP, SWAMP])
        .hand(P0, &[SPLINTER])
        .library(P0, &[ISLAND])
        .actions(&[
            ME.casts(SPLINTER),
            Resolve,
            counters(SPLINTER, CounterKind::PlusOne, 0),
        ]),
];

/// "If her sneak cost was paid this turn": on a later turn the same Karai returns the card to a hand.
const THIS_TURN: &[Scenario] = &[
    Scenario::new(
        "Karai returns a card to the battlefield only in the turn her sneak cost was paid",
    )
    .battlefield(P0, &[BEARS, SWAMP, SWAMP, PLAINS, PLAINS])
    .hand(P0, &[KARAI])
    .graveyard(P0, &[ELK, THOPTER])
    .library(P0, &[ISLAND; 3])
    .library(P1, &[ISLAND; 3])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::DeclareBlockers),
        casts_for(KARAI, PRINTED),
        Resolve,
        ME.attacking(KARAI, 1),
        ME.passes(),
        ME.targets(ELK),
        Resolve,
        ME.controls(ELK, 1),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(KARAI),
        ME.done_attacking(),
        advance_to(3, TurnStep::CombatDamage),
        Resolve,
        ME.has(Zone::Hand, THOPTER, 1),
    ]),
    Scenario::new("Karai cast from a graveyard for her own sneak cost remembers that it was paid")
        .interaction(&[TEEN])
        .battlefield(
            P0,
            &[
                TEEN, BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, PLAINS,
            ],
        )
        .graveyard(P0, &[KARAI, ELK])
        .actions(&[
            ME.activates(TEEN, 1),
            Resolve,
            ME.activates(TEEN, 3),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
            casts_for(KARAI, PRINTED),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.controls(ELK, 1),
        ]),
];

/// Turncoat Kunoichi exiles for good if her sneak cost was paid. Exiled and returned, she is a new
/// object (CR 400.7) for which nothing was paid, so what she exiles then comes back when she leaves.
const BLINKED: &[Scenario] =
    &[
        Scenario::new("Turncoat Kunoichi forgets her sneak cost when she is exiled and returned")
            .interaction(&[names::CLOUDSHIFT, names::MURDER])
            .battlefield(
                P0,
                &[
                    BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, PLAINS, PLAINS, PLAINS,
                ],
            )
            .hand(P0, &[TURNCOAT, names::CLOUDSHIFT, names::MURDER])
            .battlefield(P1, &[ELK, THOPTER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.passes(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                casts_for(TURNCOAT, PRINTED),
                Resolve,
                ME.targets(ELK),
                Resolve,
                THEM.has(Zone::Exile, ELK, 1),
                ME.casts(names::CLOUDSHIFT),
                Resolve,
                // The Thopter is the one creature left to choose.
                Resolve,
                THEM.has(Zone::Exile, THOPTER, 1),
                ME.casts(names::MURDER),
                Resolve,
                THEM.controls(THOPTER, 1),
                THEM.has(Zone::Exile, ELK, 1),
            ]),
    ];

/// A trigger that asks about the sneak cost of a creature that has left reads what the creature last was
/// (CR 608.2h): what was paid for it, and that it entered this turn.
const DEPARTED: &[Scenario] =
    &[
        Scenario::new("Turncoat Kunoichi cast for her mana cost exiles nothing once she has left")
            .interaction(&[names::MURDER])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
            .hand(P0, &[TURNCOAT])
            .battlefield(P1, &[ELK, SWAMP, SWAMP, SWAMP])
            .hand(P1, &[names::MURDER])
            .actions(&[
                ME.casts(TURNCOAT),
                Resolve,
                ME.passes(),
                THEM.casts(names::MURDER),
                THEM.targets(TURNCOAT),
                Resolve,
                ME.has(Zone::Graveyard, TURNCOAT, 1),
                stack(0),
                THEM.controls(ELK, 1),
            ]),
    ];

/// The same of Karai, whose sneak cost was paid this turn.
const DEPARTED_THIS_TURN: &[Scenario] =
    &[
        Scenario::new("Karai's trigger returns a card to the battlefield though she has left")
            .interaction(&[names::MURDER])
            .battlefield(
                P0,
                &[BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, PLAINS, PLAINS],
            )
            .hand(P0, &[KARAI, names::MURDER])
            .graveyard(P0, &[ELK])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::DeclareBlockers),
                casts_for(KARAI, PRINTED),
                Resolve,
                advance_to(1, TurnStep::CombatDamage),
                ME.casts(names::MURDER),
                Resolve,
                ME.has(Zone::Graveyard, KARAI, 1),
                Resolve,
                ME.controls(ELK, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TEEN, FROM_THE_GRAVEYARD),
    (LEONARDO, SMALL_CREATURES),
    (MIKEY, TOP_WITH_A_COUNTER),
    (KARAI, THIS_TURN),
    (TURNCOAT, BLINKED),
    (TURNCOAT, DEPARTED),
    (KARAI, DEPARTED_THIS_TURN),
];
