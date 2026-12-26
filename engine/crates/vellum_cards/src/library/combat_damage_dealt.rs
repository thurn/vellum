//! Combat damage a player was dealt this turn: how much, and by what kind of creature
//! ([CR 608.2i]): "Some effects look back in time and require information about previous game
//! states and actions rather than considering the current game state." Sidequest: Play Blitzball
//! and Blitzball.
//!
//! Also "whenever a creature you control deals combat damage to a planeswalker" (Zagras, Thief of
//! Heartbeats).
//!
//! [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const SIDEQUEST: &str = names::SIDEQUEST_PLAY_BLITZBALL;
const WORLD_CHAMPION: &str = "World Champion, Celestial Weapon";
const BLITZBALL: &str = names::BLITZBALL;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A legendary 2/2 with no abilities.
const LEGEND: &str = names::ISAMARU_HOUND_OF_KONDA;
/// A 3/3 with no abilities.
const THREE: &str = props::GREEN_WHITE_CREATURE.card;

/// The Sidequest's first trigger gives `card`, its controller's only creature, +2/+0, and it
/// attacks.
const fn boosted(card: &'static str) -> [Action; 4] {
    [
        advance_to(1, TurnStep::BeginningOfCombat),
        Resolve,
        ME.passes(),
        ME.attacks_with(card),
    ]
}

const FOUR_POWER: &str = names::SERRA_ANGEL;
const ANGEL: [Action; 4] = boosted(FOUR_POWER);
const WOLF: [Action; 4] = boosted(THREE);

/// "If a player was dealt 6 or more combat damage this turn" counts what one player was dealt,
/// and noncombat damage adds nothing to it. "Then attach it to a creature you control" chooses as
/// it resolves and targets nothing.
const SIX_OR_MORE: &[Scenario] = &[
    Scenario::new("6 combat damage transforms the Sidequest and attaches it")
        .interaction(&[FOUR_POWER])
        .battlefield(P0, &[SIDEQUEST, FOUR_POWER])
        .actions(&[
            ANGEL[0],
            ANGEL[1],
            ANGEL[2],
            ANGEL[3],
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(14),
            Resolve,
            ME.controls(WORLD_CHAMPION, 1),
            ME.pt(FOUR_POWER, 8, 4),
        ]),
    Scenario::new("5 combat damage and 3 from a Lightning Bolt do not transform the Sidequest")
        .interaction(&[BOLT])
        .battlefield(P0, &[SIDEQUEST, THREE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            WOLF[0],
            WOLF[1],
            WOLF[2],
            WOLF[3],
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(12),
            ME.controls(SIDEQUEST, 1),
            ME.pt(THREE, 5, 3),
        ]),
];

/// `attacker` deals the opponent combat damage in the first turn.
const fn hits(attacker: &'static str) -> [Action; 4] {
    [
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(attacker),
        advance_to(1, TurnStep::PostcombatMain),
    ]
}

const LEGEND_HITS: [Action; 4] = hits(LEGEND);
const WOLF_HITS: [Action; 4] = hits(THREE);

/// "Activate only if an opponent was dealt combat damage by a legendary creature this turn" asks
/// what the creature was as it dealt the damage, so it holds after the creature has died.
const BY_A_LEGEND: &[Scenario] = &[
    Scenario::new("Blitzball's goal counts a legendary creature that has died since")
        .interaction(&[LEGEND, BOLT])
        .battlefield(P0, &[BLITZBALL, LEGEND, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.can_activate(BLITZBALL, false),
            LEGEND_HITS[0],
            LEGEND_HITS[1],
            LEGEND_HITS[2],
            LEGEND_HITS[3],
            ME.casts(BOLT),
            ME.targets(LEGEND),
            Resolve,
            ME.has(Zone::Graveyard, LEGEND, 1),
            ME.can_activate(BLITZBALL, true),
            ME.activates(BLITZBALL, 1),
            Resolve,
            ME.has(Zone::Graveyard, BLITZBALL, 1),
            ME.has(Zone::Hand, names::ISLAND, 2),
        ]),
    Scenario::new("Blitzball's goal does not count a creature that is not legendary")
        .battlefield(P0, &[BLITZBALL, THREE])
        .actions(&[
            WOLF_HITS[0],
            WOLF_HITS[1],
            WOLF_HITS[2],
            WOLF_HITS[3],
            THEM.life(17),
            ME.can_activate(BLITZBALL, false),
        ]),
    Scenario::new("Blitzball's goal does not count damage dealt to its controller")
        .interaction(&[LEGEND])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BLITZBALL])
        .battlefield(P1, &[LEGEND])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(LEGEND),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
            THEM.passes(),
            ME.can_activate(BLITZBALL, false),
        ]),
];

const ZAGRAS: &str = names::ZAGRAS_THIEF_OF_HEARTBEATS;
const WALKER: &str = props::PLANESWALKER.card;
const SORCERER: &str = names::PRODIGAL_SORCERER;

/// "Whenever a creature you control deals combat damage to a planeswalker, destroy that
/// planeswalker" triggers for a creature other than Zagras too, whatever loyalty is left.
const TO_A_PLANESWALKER: &[Scenario] = &[
    Scenario::new(
        "combat damage to a planeswalker destroys it with Zagras, and to its controller does not",
    )
    .battlefield(P0, &[ZAGRAS, props::VANILLA.card, THREE])
    .battlefield(P1, &[WALKER])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(THREE),
        ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
        ME.attacks_with(props::VANILLA.card),
        ME.chooses(DecisionKind::AttackTarget, WALKER),
        ME.done_attacking(),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(17),
        THEM.has(Zone::Graveyard, WALKER, 1),
    ]),
    Scenario::new("noncombat damage to a planeswalker does not trigger Zagras")
        .interaction(&[SORCERER])
        .battlefield(P0, &[ZAGRAS, SORCERER])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.activates(SORCERER, 0),
            ME.targets(WALKER),
            Resolve,
            stack(0),
            THEM.has_loyalty(WALKER, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SIDEQUEST, SIX_OR_MORE),
    (BLITZBALL, BY_A_LEGEND),
    (ZAGRAS, TO_A_PLANESWALKER),
];
