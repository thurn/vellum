//! Each player rolls a die, and the highest result bars the players who have it from being attacked
//! ([CR 508.1c], [CR 706.2], [CR 706.6]): Chaos Dragon. The players roll in turn order, so each
//! scenario's results are player 0's, then player 1's, then player 2's.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
//! [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const DRAGON: &str = names::CHAOS_DRAGON;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const GUIDE: &str = names::PIXIE_GUIDE;
const WALKER: &str = props::PLANESWALKER.card;
const MOUNTAIN: &str = names::MOUNTAIN;

const DUEL: Scenario = Scenario::setup().battlefield(P0, &[DRAGON]);

const TABLE: Scenario = Scenario::setup()
    .seats(3)
    .library(P0, &[MOUNTAIN; 4])
    .library(P1, &[MOUNTAIN; 4])
    .library(P2, &[MOUNTAIN; 4])
    .battlefield(P0, &[DRAGON]);

/// The Dragon's trigger resolves in the beginning of combat step.
const ROLLED: [Action; 2] = [advance_to(1, TurnStep::BeginningOfCombat), Resolve];
const FOUGHT: Action = advance_to(1, TurnStep::PostcombatMain);

const TWO_PLAYERS: &[Scenario] = &[
    DUEL.titled("Chaos Dragon attacks the opponent its controller outrolled")
        .rolls(&[15, 4])
        // Attacking the one opponent is the one choice, so nothing is asked.
        .actions(&[ROLLED[0], ROLLED[1], FOUGHT, THEM.life(16)]),
    DUEL.titled("Chaos Dragon stays home when the opponent rolled highest")
        .rolls(&[4, 15])
        .actions(&[
            ROLLED[0],
            ROLLED[1],
            FOUGHT,
            THEM.life(20),
            ME.tapped(DRAGON, 0),
        ]),
    DUEL.titled("an opponent tied with Chaos Dragon's controller can't be attacked")
        .rolls(&[12, 12])
        .actions(&[ROLLED[0], ROLLED[1], FOUGHT, THEM.life(20)]),
    DUEL.titled("Chaos Dragon can't attack a planeswalker of the player who rolled highest")
        .rolls(&[4, 15])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ROLLED[0],
            ROLLED[1],
            FOUGHT,
            THEM.life(20),
            THEM.has_loyalty(WALKER, 3),
            ME.tapped(DRAGON, 0),
        ]),
];

/// The ban lasts for one combat. The next combat phase of the turn has a roll of its own.
const SECOND_COMBAT: Scenario = DUEL
    .interaction(&[ASSAULT])
    .battlefield(P0, &[DRAGON, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[ASSAULT]);

const EACH_COMBAT: &[Scenario] = &[
    SECOND_COMBAT
        .titled("a ban of the first combat is over in the second")
        .rolls(&[4, 15, 15, 4])
        .actions(&[
            ROLLED[0],
            ROLLED[1],
            FOUGHT,
            THEM.life(20),
            ME.casts(ASSAULT),
            Resolve,
            ROLLED[0],
            ROLLED[1],
            FOUGHT,
            THEM.life(16),
        ]),
    SECOND_COMBAT
        .titled("the second combat's roll bars a player attacked in the first")
        .rolls(&[15, 4, 4, 15])
        .actions(&[
            ROLLED[0],
            ROLLED[1],
            FOUGHT,
            THEM.life(16),
            ME.casts(ASSAULT),
            Resolve,
            ROLLED[0],
            ROLLED[1],
            FOUGHT,
            THEM.life(16),
        ]),
];

/// See CR 706.6: a roll ignored "is considered to have never happened".
const WITH_ADVANTAGE: &[Scenario] = &[
    DUEL.titled("the higher of an opponent's two dice bars Chaos Dragon")
        .interaction(&[GUIDE])
        .rolls(&[10, 4, 15])
        .battlefield(P1, &[GUIDE])
        .actions(&[ROLLED[0], ROLLED[1], FOUGHT, THEM.life(20)]),
    DUEL.titled("the lower of its controller's two dice does not hold Chaos Dragon back")
        .interaction(&[GUIDE])
        .rolls(&[4, 15, 10])
        .permanents(P0, &[vellum_scenario::Permanent::new(GUIDE).tapped()])
        .actions(&[ROLLED[0], ROLLED[1], FOUGHT, THEM.life(16)]),
];

const THREE_PLAYERS: &[Scenario] = &[
    TABLE
        .titled("Chaos Dragon attacks the opponent who did not roll highest")
        .rolls(&[10, 20, 3])
        .actions(&[
            ROLLED[0],
            ROLLED[1],
            FOUGHT,
            Player(P1).life(20),
            Player(P2).life(16),
        ]),
    TABLE
        .titled("two opponents tied for the highest result can't be attacked")
        .rolls(&[5, 9, 9])
        .actions(&[
            ROLLED[0],
            ROLLED[1],
            FOUGHT,
            Player(P1).life(20),
            Player(P2).life(20),
            ME.tapped(DRAGON, 0),
        ]),
    TABLE
        .titled("a tie with one opponent leaves the other to attack")
        .rolls(&[9, 5, 9])
        .actions(&[
            ROLLED[0],
            ROLLED[1],
            FOUGHT,
            Player(P1).life(16),
            Player(P2).life(20),
        ]),
    TABLE
        .titled("only the planeswalker of the barred player is out of Chaos Dragon's reach")
        .rolls(&[10, 20, 3])
        .battlefield(P1, &[WALKER])
        .battlefield(P2, &[WALKER])
        .actions(&[
            ROLLED[0],
            ROLLED[1],
            ME.passes(),
            // Player 2 and their planeswalker.
            ME.deciding(DecisionKind::AttackTarget, 2),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            FOUGHT,
            Player(P1).life(20),
            Player(P1).has_loyalty(WALKER, 3),
            Player(P2).life(16),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DRAGON, TWO_PLAYERS),
    (DRAGON, EACH_COMBAT),
    (DRAGON, WITH_ADVANTAGE),
    (DRAGON, THREE_PLAYERS),
];
