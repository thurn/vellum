//! Triggers on giving a gift ([CR 702.174c](https://yawgatog.com/resources/magic-rules/#R702174c)),
//! at the second main phase, and on combat damage by a creature that an ability watches.

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::prelude::{DecisionKind, P2, Pick};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GERBILS: &str = names::JOLLY_GERBILS;
const HUNGER: &str = names::NOCTURNAL_HUNGER;
const SHOOTER: &str = names::SCRAPSHOOTER;
const MENTOR: &str = names::FIREGLASS_MENTOR;
const LURKER: &str = names::LONG_RIVER_LURKER;
const PROPHET: &str = names::POND_PROPHET;
const VANILLA: &str = props::VANILLA.card;

/// `card` cast with its gift promised.
const fn promised(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// "Whenever you give a gift, draw a card": an instant gives its gift as it resolves, and a
/// permanent as its gift ability resolves.
pub const GIFTS: &[Scenario] = &[
    Scenario::new("Jolly Gerbils draws once a promised instant has resolved")
        .interaction(&[HUNGER])
        .hand(P0, &[HUNGER])
        .battlefield(P0, &[GERBILS, names::SWAMP, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[VANILLA])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            promised(HUNGER),
            ME.targets(VANILLA),
            ME.has_cards(Zone::Hand, 0),
            Resolve,
            THEM.controls(VANILLA, 0),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Jolly Gerbils draws nothing for an instant cast without its gift")
        .interaction(&[HUNGER])
        .hand(P0, &[HUNGER])
        .battlefield(P0, &[GERBILS, names::SWAMP, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[VANILLA])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(HUNGER),
            ME.targets(VANILLA),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
            ME.life(18),
        ]),
    Scenario::new("Jolly Gerbils draws once a permanent's gift ability has resolved")
        .interaction(&[SHOOTER, names::MANA_CRYPT])
        .hand(P0, &[SHOOTER])
        .battlefield(P0, &[GERBILS, names::FOREST, names::FOREST, names::FOREST])
        .battlefield(P1, &[names::MANA_CRYPT])
        .library(P0, &[names::FOREST, names::FOREST])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            promised(SHOOTER),
            Resolve,
            Action::order_trigger(P0, SHOOTER, 1),
            ME.has_cards(Zone::Hand, 0),
            Resolve,
            Resolve,
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 1),
            THEM.has(Zone::Hand, names::ISLAND, 1),
        ]),
];

/// "At the beginning of your second main phase, if an opponent lost life this turn, exile the
/// top two cards of your library. Choose one of them. Until end of turn, you may play that
/// card."
pub const SECOND_MAIN: &[Scenario] = &[
    Scenario::new("Fireglass Mentor lets its controller play one of two cards after an attack")
        .battlefield(P0, &[MENTOR])
        .library(P0, &[names::MOUNTAIN, names::PLAINS, names::ISLAND])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MENTOR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            stack(1),
            Resolve,
            ME.picks(names::PLAINS),
            ME.plays(names::PLAINS),
            ME.controls(names::PLAINS, 1),
            ME.has(Zone::Exile, names::MOUNTAIN, 1),
        ]),
    Scenario::new("Fireglass Mentor does not trigger when no opponent lost life")
        .battlefield(P0, &[MENTOR])
        .library(P0, &[names::MOUNTAIN, names::PLAINS, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            stack(0),
            ME.has_cards(Zone::Exile, 0),
        ]),
];

/// "When this creature enters, target creature you control can't be blocked this turn. Whenever
/// that creature deals combat damage this turn, you may exile it. If you do, return it to the
/// battlefield under its owner's control."
pub const WATCHED: &[Scenario] = &[Scenario::new(
    "Long River Lurker's watched creature returns untapped after it deals combat damage",
)
.hand(P0, &[LURKER])
.battlefield(P0, &[VANILLA, names::ISLAND, names::ISLAND, names::ISLAND])
.battlefield(P1, &[VANILLA])
.actions(&[
    ME.casts(LURKER),
    Resolve,
    ME.targets(VANILLA),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(VANILLA),
    advance_to(1, TurnStep::CombatDamage),
    THEM.life(18),
    stack(1),
    Resolve,
    ME.yes(),
    ME.controls(VANILLA, 1),
    ME.tapped(VANILLA, 0),
])];

/// "Other Frogs you control have ward {1}."
pub const FROG_WARD: &[Scenario] =
    &[
        Scenario::new(
            "Long River Lurker gives another Frog ward that counters removal left unpaid",
        )
        .interaction(&[PROPHET])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[LURKER, PROPHET])
        .battlefield(P1, &[names::ISLAND; 4])
        .hand(P1, &[props::REMOVAL.card])
        .actions(&[
            THEM.casts(props::REMOVAL.card),
            THEM.targets(PROPHET),
            stack(2),
            Resolve,
            THEM.no(),
            stack(0),
            ME.controls(PROPHET, 1),
        ]),
    ];

const BOMBARD: &str = names::HAPHAZARD_BOMBARDMENT;
const DOLL: &str = names::STUFFY_DOLL;
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
const TREASON: &str = names::ACT_OF_TREASON;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const PEST: &str = names::CHANCE_ENCOUNTER;

/// Seven Mountains: Haphazard Bombardment, and Act of Treason's third mana after it is cast a
/// turn later.
const MOUNTAINS: [&str; 7] = [names::MOUNTAIN; 7];

/// "Choose four nonenchantment permanents you don't control and put an aim counter on each of
/// them. At the beginning of your end step, if two or more permanents you don't control have an
/// aim counter on them, destroy one of those permanents at random."
pub const AIMED: &[Scenario] = &[
    Scenario::new("Haphazard Bombardment aims at all there are and passes over an indestructible")
        .interaction(&[DOLL])
        .hand(P0, &[BOMBARD])
        .battlefield(P0, &MOUNTAINS)
        .battlefield(P1, &[DOLL, BEARS])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(BOMBARD),
            Resolve,
            Resolve,
            ME.counters(BOMBARD, CounterKind::Aim, 0),
            THEM.counters(DOLL, CounterKind::Aim, 1),
            THEM.counters(BEARS, CounterKind::Aim, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.controls(DOLL, 1),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Haphazard Bombardment does not trigger with one permanent aimed at")
        .hand(P0, &[BOMBARD])
        .battlefield(P0, &MOUNTAINS)
        .battlefield(P1, &[BEARS])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(BOMBARD),
            Resolve,
            Resolve,
            THEM.counters(BEARS, CounterKind::Aim, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("A counter removed in response leaves Haphazard Bombardment too few")
        .interaction(&[HEXMAGE])
        .hand(P0, &[BOMBARD])
        .battlefield(P0, &MOUNTAINS)
        .battlefield(P1, &[BEARS, GIANT, HEXMAGE])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(BOMBARD),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::End),
            ME.passes(),
            THEM.activates(HEXMAGE, 0),
            THEM.targets(BEARS),
            Resolve,
            THEM.counters(BEARS, CounterKind::Aim, 0),
            THEM.counters(GIANT, CounterKind::Aim, 1),
            stack(0),
            THEM.controls(BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("A stolen permanent is no longer one Haphazard Bombardment can destroy")
        .interaction(&[TREASON])
        .hand(P0, &[BOMBARD, TREASON])
        .battlefield(P0, &[names::MOUNTAIN; 9])
        .battlefield(P1, &[BEARS, GIANT])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(BOMBARD),
            Resolve,
            Resolve,
            ME.casts(TREASON),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("Haphazard Bombardment aims at four of the permanents that are no enchantment")
        .interaction(&[PEST, DOLL])
        .hand(P0, &[BOMBARD])
        .battlefield(P0, &MOUNTAINS)
        .battlefield(P1, &[DOLL, BEARS, GIANT, names::FOREST, names::SWAMP, PEST])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(BOMBARD),
            Resolve,
            Resolve,
            ME.picks(DOLL),
            ME.picks(BEARS),
            ME.picks(names::FOREST),
            ME.picks(names::SWAMP),
            THEM.counters(GIANT, CounterKind::Aim, 0),
            THEM.counters(PEST, CounterKind::Aim, 0),
            THEM.counters(BEARS, CounterKind::Aim, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.has_cards(Zone::Graveyard, 1),
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("Haphazard Bombardment counts the permanents of every opponent together")
        .interaction(&[DOLL])
        .seats(3)
        .hand(P0, &[BOMBARD])
        .battlefield(P0, &MOUNTAINS)
        .battlefield(P1, &[DOLL])
        .battlefield(P2, &[BEARS])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(BOMBARD),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.controls(DOLL, 1),
            Action::assert(Assertion::Controls {
                player: P2,
                card: BEARS,
                count: 0,
            }),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GERBILS, GIFTS),
    (MENTOR, SECOND_MAIN),
    (LURKER, WATCHED),
    (LURKER, FROG_WARD),
    (BOMBARD, AIMED),
];
