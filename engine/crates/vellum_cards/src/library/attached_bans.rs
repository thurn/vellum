//! A ban on attacking and blocking that an Aura makes of the creature it enchants
//! ([CR 508.1c], [CR 509.1b]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;

/// The enchanted creature is offered neither as a blocker nor, on its controller's turn, as
/// an attacker, while their other creature is offered both times.
pub const CANT_ATTACK_OR_BLOCK: &[Scenario] = &[Scenario::new(
    "a creature enchanted with Pacifism is offered neither as an attacker nor as a blocker",
)
.hand(P0, &[names::PACIFISM])
.battlefield(P0, &[names::PLAINS, names::PLAINS, GROUND])
.battlefield(P1, &[FLIER, GROUND])
.actions(&[
    ME.casts(names::PACIFISM),
    ME.targets(FLIER),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(GROUND),
    THEM.deciding(DecisionKind::Blocker, 2),
    THEM.answers(DecisionKind::Blocker, Pick::Done),
    advance_to(1, TurnStep::EndOfCombat),
    THEM.life(18),
    advance_to(2, TurnStep::BeginningOfCombat),
    THEM.passes(),
    THEM.deciding(DecisionKind::Attacker, 2),
    THEM.done_attacking(),
    advance_to(2, TurnStep::PostcombatMain),
    ME.life(20),
])];

const SANCTUM: &str = names::STUCK_IN_SUMMONERS_SANCTUM;

/// "Enchanted permanent doesn't untap during its controller's untap step and its activated
/// abilities can't be activated." ([CR 602.5]): "A player can't begin to activate an ability
/// that's prohibited from being activated." Another permanent's abilities are untouched.
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
pub const CANT_ACTIVATE: &[Scenario] = &[
    Scenario::new("the abilities of a permanent stuck in Summoner's Sanctum can't be activated")
        .interaction(&[names::MOGG_FANATIC])
        .hand(P0, &[SANCTUM])
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::MOGG_FANATIC])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(SANCTUM),
            Resolve,
            Resolve,
            THEM.tapped(names::MOGG_FANATIC, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.tapped(names::MOGG_FANATIC, 1),
            THEM.can_activate(names::MOGG_FANATIC, false),
        ]),
    Scenario::new("a mana ability of a permanent stuck in Summoner's Sanctum can't be activated")
        .interaction(&[names::KRARK_CLAN_IRONWORKS, names::BONESPLITTER])
        .hand(P0, &[SANCTUM])
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P1, &[names::BONESPLITTER, names::PLAINS])
        .battlefield(
            P1,
            &[names::KRARK_CLAN_IRONWORKS, props::COLORLESS_CREATURE.card],
        )
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(SANCTUM),
            ME.targets(names::KRARK_CLAN_IRONWORKS),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            // To pass, or to play one of two lands: the Ironworks pays for no artifact.
            THEM.deciding(DecisionKind::Priority, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::PACIFISM, CANT_ATTACK_OR_BLOCK),
    (SANCTUM, CANT_ACTIVATE),
];
