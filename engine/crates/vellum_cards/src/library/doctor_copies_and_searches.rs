//! A copy that lasts while another creature stays tapped, a mass copy that drops the legendary
//! supertype, a search of one or both zones whose
//! finds enter the battlefield if the spell was kicked, and an ability that triggers on a spell
//! with cascade.

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const ZYGON: &str = names::ZYGON_INFILTRATOR;
const TWIDDLE: &str = names::TWIDDLE;
const FIVE: &str = names::THE_FIVE_DOCTORS;
const FIRST: &str = names::THE_FIRST_DOCTOR;
const SECOND: &str = names::THE_SECOND_DOCTOR;
const ELF: &str = names::BLOODBRAID_ELF;
const NANOGENE: &str = names::NANOGENE_CONVERSION;
const RAISE: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";
/// A legendary 2/2 creature.
const HOUND: &str = names::ISAMARU_HOUND_OF_KONDA;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
/// A 2/2 creature.
const CUB: &str = props::GREEN_CREATURE.card;
const QUANDRIX: &str = names::QUANDRIX_THE_PROOF;
const MARAUDER: &str = names::BLOODBRAID_MARAUDER;
const TARDIS: &str = names::TARDIS;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;

const WHILE_TAPPED: &[Scenario] = &[
    Scenario::new("Zygon Infiltrator copies a token, and the copy goes on while it stays tapped")
        .interaction(&[RAISE])
        .hand(P1, &[RAISE])
        .battlefield(P0, &[ZYGON, ISLAND, ISLAND, ISLAND])
        .permanents(P1, &[Permanent::token(SOLDIER)])
        .actions(&[
            ME.activates(ZYGON, 0),
            Resolve,
            ME.has(Zone::Battlefield, SOLDIER, 1),
            THEM.tapped(SOLDIER, 1),
        ]),
    Scenario::new(
    "Zygon Infiltrator's copy ends once the creature untaps, and tapping it again changes nothing",
)
.interaction(&[TWIDDLE])
.battlefield(P0, &[ZYGON, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
.battlefield(P1, &[CUB])
// The second Twiddle stays in hand, so the game waits for its caster after the first.
.hand(P0, &[TWIDDLE, TWIDDLE])
.actions(&[
    ME.activates(ZYGON, 0),
    Resolve,
    ME.has(Zone::Battlefield, CUB, 1),
    THEM.tapped(CUB, 1),
    THEM.counters(CUB, CounterKind::Stun, 1),
    // Twiddle in hand makes each priority a decision.
    ME.passes(),
    ME.passes(),
    ME.done_attacking(),
    // The first untap step removes the stun counter instead, so the copy goes on.
    advance_to(2, TurnStep::Upkeep),
    THEM.tapped(CUB, 1),
    ME.has(Zone::Battlefield, CUB, 1),
    advance_to(3, TurnStep::PrecombatMain),
    ME.passes(),
    ME.passes(),
    ME.done_attacking(),
    advance_to(4, TurnStep::Upkeep),
    THEM.tapped(CUB, 0),
    ME.has(Zone::Battlefield, ZYGON, 1),
    THEM.passes(),
    ME.casts(TWIDDLE),
    ME.targets(CUB),
    Resolve,
    ME.yes(),
    THEM.tapped(CUB, 1),
    ME.has(Zone::Battlefield, ZYGON, 1),
]),
];

/// P0 casts The Five Doctors with its kicker.
const KICKED: Action = Action::Cast {
    player: P0,
    card: FIVE,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

const BOTH_ZONES: &[Scenario] = &[
    Scenario::new("A kicked Five Doctors puts Doctors from both zones onto the battlefield")
        .interaction(&[FIRST, SECOND])
        .hand(P0, &[FIVE])
        .battlefield(P0, &[FOREST; 11])
        .library(P0, &[SECOND, FOREST])
        .graveyard(P0, &[FIRST])
        .actions(&[
            KICKED,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            // The library's Doctor first: XMage asks for each zone in turn.
            ME.picks_up_to(SECOND),
            ME.picks_up_to(FIRST),
            ME.has(Zone::Battlefield, FIRST, 1),
            ME.has(Zone::Battlefield, SECOND, 1),
        ]),
    Scenario::new("An unkicked Five Doctors finds a Doctor in the graveyard alone")
        .interaction(&[FIRST])
        .hand(P0, &[FIVE])
        .battlefield(P0, &[FOREST; 6])
        .graveyard(P0, &[FIRST])
        .actions(&[
            ME.casts(FIVE),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.picks_up_to(FIRST),
            ME.has(Zone::Hand, FIRST, 1),
        ]),
];

const WITH_CASCADE: &[Scenario] =
    &[
        Scenario::new("The First Doctor grows as its controller casts a spell with cascade")
            .interaction(&[ELF])
            .battlefield(P0, &[FIRST, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[ELF])
            .library(P0, &[FOREST, FOREST])
            .actions(&[
                ME.casts(ELF),
                ME.chooses(DecisionKind::TriggerOrder, FIRST),
                ME.counters(FIRST, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("The First Doctor grows as a spell is cast with cascade that Quandrix gives")
            .interaction(&[QUANDRIX, BOLT])
            .battlefield(P0, &[FIRST, QUANDRIX, MOUNTAIN])
            .hand(P0, &[BOLT])
            .library(P0, &[FOREST, FOREST])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.chooses(DecisionKind::TriggerOrder, FIRST),
                ME.targets(FIRST),
                ME.counters(FIRST, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("The First Doctor grows as Bloodbraid Marauder gives itself cascade")
            .interaction(&[MARAUDER, BOLT, DIVINATION])
            .battlefield(P0, &[FIRST, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[MARAUDER])
            .graveyard(P0, &[FOREST, BOLT, CUB, DIVINATION])
            .library(P0, &[FOREST, FOREST])
            .actions(&[
                ME.casts(MARAUDER),
                ME.chooses(DecisionKind::TriggerOrder, FIRST),
                ME.counters(FIRST, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("The First Doctor grows as a spell is cast with the cascade TARDIS gives")
            .interaction(&[TARDIS, DIVINATION])
            .battlefield(P0, &[TARDIS, FIRST, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[DIVINATION])
            .library(P0, &[FOREST, FOREST, FOREST, FOREST])
            .actions(&[
                ME.activates(TARDIS, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TARDIS),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(DIVINATION),
                ME.chooses(DecisionKind::TriggerOrder, FIRST),
                ME.targets(FIRST),
                ME.counters(FIRST, CounterKind::PlusOne, 1),
            ]),
    ];

/// Each other creature, whoever controls it, becomes a copy that isn't legendary, so the legend
/// rule takes none of them, and each is itself again as the turn ends.
const EACH_OTHER: &[Scenario] =
    &[
        Scenario::new("Nanogene Conversion's copies of a legendary creature are not legendary")
            .hand(P0, &[NANOGENE])
            .battlefield(P0, &[HOUND, CUB, ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[CUB])
            .actions(&[
                ME.casts(NANOGENE),
                ME.targets(HOUND),
                Resolve,
                ME.has(Zone::Battlefield, HOUND, 2),
                THEM.has(Zone::Battlefield, HOUND, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                ME.has(Zone::Battlefield, HOUND, 1),
                ME.has(Zone::Battlefield, CUB, 1),
                THEM.has(Zone::Battlefield, CUB, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ZYGON, WHILE_TAPPED),
    (NANOGENE, EACH_OTHER),
    (FIVE, BOTH_ZONES),
    (FIRST, WITH_CASCADE),
];
