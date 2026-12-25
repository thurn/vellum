//! Permanents that sources of some colors can't target, and creatures that creatures of a color
//! can't block: "can't be the target of nongreen spells your opponents control or abilities from
//! nongreen sources your opponents control", and hexproof from a color chosen as an ability
//! resolves ([CR 702.11d]) with "It can't be blocked by creatures of that color this turn"
//! ([CR 509.1b]).
//!
//! [CR 702.11d]: https://yawgatog.com/resources/magic-rules/#R70211d
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b

use vellum_card::{Colors, CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const THRUN: &str = names::THRUN_BREAKER_OF_SILENCE;
const SKRELV: &str = names::SKRELV_DEFECTOR_MITE;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const GROWTH: &str = names::GIANT_GROWTH;
const DUNES: &str = names::GRASPING_DUNES;
const SPEAR: &str = names::SHADOWSPEAR;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;
/// A green 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A blue 2/1.
const BLUE: &str = props::VANILLA.card;

/// Whether `player` may cast `card` from their hand now.
const fn may_cast(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Hand,
        card,
        available,
    })
}

/// "Thrun can't be the target of nongreen spells your opponents control or abilities from
/// nongreen sources your opponents control."
const NONGREEN: &[Scenario] = &[
    Scenario::new("Thrun can be the target of an opponent's green spell, not of their white one")
        .interaction(&[SWORDS, GROWTH])
        .battlefield(P0, &[PLAINS, FOREST])
        .hand(P0, &[SWORDS, GROWTH])
        .battlefield(P1, &[THRUN])
        .actions(&[
            may_cast(ME, SWORDS, false),
            ME.casts(GROWTH),
            Resolve,
            THEM.pt(THRUN, 8, 8),
        ]),
    Scenario::new("Thrun can't be the target of an ability of an opponent's colorless source")
        .interaction(&[DUNES, GROWTH])
        .battlefield(P0, &[DUNES, FOREST])
        // It can target Thrun, so there is something to do.
        .hand(P0, &[GROWTH])
        .battlefield(P1, &[THRUN])
        .actions(&[may_cast(ME, GROWTH, true), ME.can_activate(DUNES, false)]),
    Scenario::new("Thrun's controller can target it with a white spell")
        .interaction(&[SWORDS])
        .battlefield(P0, &[PLAINS, THRUN])
        .hand(P0, &[SWORDS])
        .actions(&[
            ME.casts(SWORDS),
            Resolve,
            ME.controls(THRUN, 0),
            ME.life(25),
        ]),
    // It is no hexproof ability, so nothing that takes hexproof takes it.
    Scenario::new("Shadowspear does not let an opponent's white spell target Thrun")
        .interaction(&[SPEAR, SWORDS])
        .battlefield(P0, &[PLAINS, PLAINS, SPEAR])
        .hand(P0, &[SWORDS])
        .battlefield(P1, &[THRUN])
        .actions(&[ME.activates(SPEAR, 1), Resolve, may_cast(ME, SWORDS, false)]),
];

/// "Choose a color. Another target creature you control gains toxic 1 and hexproof from that color
/// until end of turn. It can't be blocked by creatures of that color this turn."
const CHOSEN_COLOR: &[Scenario] = &[
    Scenario::new("A creature of the color chosen for Skrelv can't block its target")
        .battlefield(P0, &[PLAINS, BEARS])
        .permanents(P0, &[vellum_scenario::Permanent::new(SKRELV)])
        .battlefield(P1, &[BLUE])
        .actions(&[
            ME.activates(SKRELV, 2),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            ME.chooses_color(Colors::BLUE),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            THEM.player_counters(CounterKind::Poison, 1),
        ]),
    Scenario::new("A creature of another color than the one chosen for Skrelv can block")
        .battlefield(P0, &[PLAINS, BEARS])
        .permanents(P0, &[vellum_scenario::Permanent::new(SKRELV)])
        .battlefield(P1, &[BLUE])
        .actions(&[
            ME.activates(SKRELV, 2),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            ME.chooses_color(Colors::RED),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, BLUE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.controls(BLUE, 0),
            THEM.player_counters(CounterKind::Poison, 0),
        ]),
    Scenario::new("A white spell can target Skrelv and not the creature with hexproof from white")
        .interaction(&[SWORDS])
        .battlefield(P0, &[PLAINS, BEARS])
        .permanents(P0, &[vellum_scenario::Permanent::new(SKRELV)])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            ME.activates(SKRELV, 2),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            ME.chooses_color(Colors::WHITE),
            THEM.casts(SWORDS),
            ME.controls(SKRELV, 0),
            ME.controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(THRUN, NONGREEN), (SKRELV, CHOSEN_COLOR)];
