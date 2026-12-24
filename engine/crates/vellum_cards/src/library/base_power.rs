//! Powers compared with the creature's own base power, and counters put on each creature by how far
//! its power is above it ([CR 208.4b]): "These effects see that creature’s characteristics after
//! applying any characteristic-defining abilities and abilities that set power and/or toughness,
//! ignoring any effects and counters that modify power and/or toughness without setting them." Then
//! a condition that counts the counters of every kind together.
//!
//! [CR 208.4b]: https://yawgatog.com/resources/magic-rules/#R2084b

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const KUTZIL: &str = names::KUTZIL_MALAMET_EXEMPLAR;
const OKINEC: &str = names::SOVEREIGN_OKINEC_AHAU;
const WARDEN: &str = names::WARDEN_OF_THE_INNER_SKY;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const BEARS: &str = props::GREEN_CREATURE.card;
const VANILLA: &str = props::VANILLA.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

const fn raised(card: &'static str, by: u8) -> Permanent {
    Permanent::new(card).counters(CounterKind::PlusOne, by)
}

const DAMAGE_BY_RAISED: &[Scenario] = &[
    Scenario::new("Kutzil draws one card for two raised creatures that deal damage together")
        .permanents(
            P0,
            &[Permanent::new(KUTZIL), raised(BEARS, 1), raised(VANILLA, 1)],
        )
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(VANILLA),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Kutzil draws nothing for creatures at their base power")
        .interaction(&[names::TARMOGOYF])
        .battlefield(P0, &[KUTZIL, BEARS, names::TARMOGOYF])
        .graveyard(P1, &[BEARS, names::ISLAND, props::INSTANT.card])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.pt(names::TARMOGOYF, 3, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(names::TARMOGOYF),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.has_cards(Zone::Hand, 0),
        ]),
    // Its power is 2, the printed one, and its base power 1.
    Scenario::new("Kutzil compares with the base power that a spell set")
        .interaction(&[names::DIMINISH])
        .permanents(
            P0,
            &[
                Permanent::new(KUTZIL),
                raised(BEARS, 1),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::DIMINISH])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::DIMINISH),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 2, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const COUNTERS_BY_DIFFERENCE: &[Scenario] = &[
    Scenario::new("Sovereign Okinec Ahau doubles the rise of each creature you control")
        .permanents(
            P0,
            &[
                Permanent::new(OKINEC),
                raised(BEARS, 2),
                raised(VANILLA, 1),
                Permanent::new(THOPTER),
            ],
        )
        .permanents(P1, &[raised(BEARS, 1)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OKINEC),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.counters(OKINEC, CounterKind::PlusOne, 0),
            ME.pt(BEARS, 6, 6),
            ME.pt(VANILLA, 4, 3),
            ME.pt(THOPTER, 0, 2),
            THEM.pt(BEARS, 3, 3),
        ]),
    // The counter on Okinec gives Formation Breaker +1/+2, after its own number was read.
    Scenario::new("Every difference is read before the first counter is put")
        .interaction(&[names::FORMATION_BREAKER, ANTHEM])
        .battlefield(P0, &[OKINEC, ANTHEM, names::FORMATION_BREAKER])
        .actions(&[
            ME.pt(names::FORMATION_BREAKER, 3, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OKINEC),
            ME.done_attacking(),
            Resolve,
            ME.counters(OKINEC, CounterKind::PlusOne, 1),
            ME.counters(names::FORMATION_BREAKER, CounterKind::PlusOne, 1),
            ME.pt(names::FORMATION_BREAKER, 5, 5),
        ]),
    Scenario::new("A power that a spell set is the base of the difference")
        .interaction(&[names::DIMINISH])
        .permanents(
            P0,
            &[
                Permanent::new(OKINEC),
                raised(BEARS, 1),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::DIMINISH])
        .actions(&[
            ME.casts(names::DIMINISH),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OKINEC),
            ME.done_attacking(),
            Resolve,
            ME.pt(BEARS, 3, 3),
        ]),
    // Layer 7d switches the 0/2 to 2/0 and the enchantment keeps it alive.
    Scenario::new("A switched power is above the base power it leaves alone")
        .interaction(&[names::INSIDE_OUT, ANTHEM])
        .battlefield(P0, &[OKINEC, THOPTER, ANTHEM, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::INSIDE_OUT])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::INSIDE_OUT),
            ME.targets(THOPTER),
            Resolve,
            ME.pt(THOPTER, 3, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OKINEC),
            ME.done_attacking(),
            Resolve,
            ME.counters(THOPTER, CounterKind::PlusOne, 3),
        ]),
    Scenario::new("Each of two like tokens gets counters for its own difference alone")
        .interaction(&[
            names::DRAGON_FODDER,
            ANTHEM,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[OKINEC, ANTHEM, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::DRAGON_FODDER])
        .actions(&[
            Player(P0).casts(names::DRAGON_FODDER),
            Resolve,
            Player(P0).token_pt("Goblin Token", 2, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(OKINEC),
            Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            Resolve,
            Player(P0).token_pt("Goblin Token", 3, 3),
        ]),
];

const COUNTERS_OF_EVERY_KIND: &[Scenario] = &[
    Scenario::new("Counters of three kinds give Warden of the Inner Sky flying and vigilance")
        .interaction(&[names::DARING_FIENDBONDER, names::ALCHEMISTS_ASSISTANT])
        .permanents(
            P0,
            &[
                raised(WARDEN, 1),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
            ],
        )
        .graveyard(
            P0,
            &[names::DARING_FIENDBONDER, names::ALCHEMISTS_ASSISTANT],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(names::DARING_FIENDBONDER, 1),
            ME.targets(WARDEN),
            Resolve,
            ME.activates(names::ALCHEMISTS_ASSISTANT, 0),
            ME.targets(WARDEN),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARDEN),
            ME.tapped(WARDEN, 0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Warden of the Inner Sky has no vigilance with two counters")
        .permanents(P0, &[raised(WARDEN, 2)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARDEN),
            ME.tapped(WARDEN, 1),
        ]),
    // The -1/-1 counter takes one +1/+1 counter with it (see CR 704.5q).
    Scenario::new("Warden of the Inner Sky loses vigilance with its third counter")
        .interaction(&[names::SCAR])
        .permanents(P0, &[raised(WARDEN, 3), Permanent::new(names::SWAMP)])
        .hand(P0, &[names::SCAR])
        .actions(&[
            ME.casts(names::SCAR),
            Resolve,
            ME.pt(WARDEN, 3, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARDEN),
            ME.tapped(WARDEN, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KUTZIL, DAMAGE_BY_RAISED),
    (OKINEC, COUNTERS_BY_DIFFERENCE),
    (WARDEN, COUNTERS_OF_EVERY_KIND),
];
