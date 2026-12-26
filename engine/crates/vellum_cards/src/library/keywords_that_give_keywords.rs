//! Static abilities that find their creatures by a keyword and give those creatures another one:
//! "Each creature you control with first strike has double strike"
//! ([CR 613.8b](https://yawgatog.com/resources/magic-rules/#R6138b)).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

/// A 2/2 creature with double strike, which gives double strike to its controller's creatures with
/// first strike.
const KWENDE: &str = names::KWENDE_PRIDE_OF_FEMEREF;
/// A 2/1 creature with first strike and nothing else.
const KNIGHT: &str = names::YOUTHFUL_KNIGHT;
const BEARS: &str = props::GREEN_CREATURE.card;
const KNIGHTHOOD: &str = names::KNIGHTHOOD;
const FURY: &str = names::KINDLED_FURY;
const TRANSMUTATION: &str = names::KASMINAS_TRANSMUTATION;
const TREASON: &str = names::ACT_OF_TREASON;
const ARCHETYPE: &str = names::ARCHETYPE_OF_COURAGE;
const SHOCK: &str = names::SHOCK;

/// Which creatures have first strike is read once every effect that gives or takes it has applied,
/// whichever began first ([CR 613.8b]): "An effect dependent on one or more other effects waits to
/// apply until just after all of those effects have been applied." A creature with both first
/// strike and double strike deals damage in both combat damage steps, and no more than that.
///
/// [CR 613.8b]: https://yawgatog.com/resources/magic-rules/#R6138b
const DOUBLE_STRIKE_FOR_FIRST_STRIKE: &[Scenario] = &[
    Scenario::new("Kwende gives double strike to a creature with printed first strike only")
        .interaction(&[KNIGHT])
        .battlefield(P0, &[KWENDE, KNIGHT, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KNIGHT),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::FirstStrikeDamage),
            THEM.life(18),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(14),
        ]),
    Scenario::new(
        "Kwende gives double strike to creatures that a later Knighthood gives first strike",
    )
    .interaction(&[KNIGHTHOOD])
    .battlefield(
        P0,
        &[KWENDE, BEARS, names::PLAINS, names::PLAINS, names::PLAINS],
    )
    .hand(P0, &[KNIGHTHOOD])
    .actions(&[
        ME.casts(KNIGHTHOOD),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(KWENDE),
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::FirstStrikeDamage),
        THEM.life(16),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(12),
    ]),
    Scenario::new(
        "Kwende gives double strike to a creature that gains first strike until end of turn",
    )
    .interaction(&[FURY])
    .battlefield(P0, &[KWENDE, BEARS, names::MOUNTAIN])
    .hand(P0, &[FURY])
    .actions(&[
        ME.casts(FURY),
        ME.targets(BEARS),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        ME.done_attacking(),
        advance_to(1, TurnStep::FirstStrikeDamage),
        THEM.life(17),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(14),
    ]),
    Scenario::new("Kwende gives nothing to a creature that lost first strike after it entered")
        .interaction(&[KNIGHT, TRANSMUTATION])
        .battlefield(P0, &[KWENDE, KNIGHT, names::ISLAND, names::ISLAND])
        .hand(P0, &[TRANSMUTATION])
        .actions(&[
            ME.casts(TRANSMUTATION),
            ME.targets(KNIGHT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KNIGHT),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(19),
        ]),
    // "Creatures your opponents control lose first strike and can't have or gain first strike."
    Scenario::new("Kwende gives nothing to a creature that can't have first strike")
        .interaction(&[KNIGHT, ARCHETYPE])
        .battlefield(P0, &[KWENDE, KNIGHT])
        .battlefield(P1, &[ARCHETYPE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KNIGHT),
            ME.done_attacking(),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new(
        "Kwende gives double strike to a creature with first strike that changes controller",
    )
    .interaction(&[KNIGHT, TREASON])
    .battlefield(
        P0,
        &[KWENDE, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN],
    )
    .battlefield(P1, &[KNIGHT])
    .hand(P0, &[TREASON])
    .actions(&[
        ME.casts(TREASON),
        ME.targets(KNIGHT),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(KNIGHT),
        ME.done_attacking(),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(16),
    ]),
    // Kwende blocks nothing, so its controller loses only what the Knight deals once.
    Scenario::new("Kwende gives nothing to another player's creature with first strike")
        .interaction(&[KNIGHT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KWENDE])
        .battlefield(P1, &[KNIGHT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(KNIGHT),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::EndOfCombat),
            ME.life(18),
        ]),
    // See CR 702.4c: "Removing double strike from a creature during the first combat damage step
    // will stop it from assigning combat damage in the second combat damage step."
    Scenario::new("a creature deals no second damage once Kwende dies in the first damage step")
        .interaction(&[KNIGHT, SHOCK])
        .battlefield(P0, &[KWENDE, KNIGHT, names::MOUNTAIN])
        .hand(P0, &[SHOCK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KNIGHT),
            ME.done_attacking(),
            advance_to(1, TurnStep::FirstStrikeDamage),
            THEM.life(18),
            ME.casts(SHOCK),
            ME.targets(KWENDE),
            Resolve,
            ME.has(Zone::Graveyard, KWENDE, 1),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    // The Bears dealt no damage in the first step, so they deal it once, in the second.
    Scenario::new("a creature that gains first strike in the first damage step deals damage once")
        .interaction(&[FURY])
        .battlefield(P0, &[KWENDE, BEARS, names::MOUNTAIN])
        .hand(P0, &[FURY])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KWENDE),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::FirstStrikeDamage),
            THEM.life(18),
            ME.casts(FURY),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(13),
        ]),
    POD.titled("Kwende gives double strike to its controller's creature against either opponent")
        .interaction(&[
            KNIGHT,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .battlefield(P0, &[KWENDE, KNIGHT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(KNIGHT),
            attacked(P2),
            Player(P0).done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            Player(P1).life(40),
            Player(P2).life(36),
        ]),
];

/// A three-seat Commander game with each commander in its owner's command zone.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
    .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
    .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA]);

/// P0's creature attacks `player`.
const fn attacked(player: vellum_engine::Seat) -> Action {
    Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player })
}

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(KWENDE, DOUBLE_STRIKE_FOR_FIRST_STRIKE)];
