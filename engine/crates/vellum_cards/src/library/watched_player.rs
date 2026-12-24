//! A delayed triggered ability with a stated duration about one player its spell chose
//! ([`vellum_card::effect::build::grant_trigger_about`]).

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;
use crate::tokens::TREASURE_TOKEN;

const HEIST: &str = names::GREAT_TRAIN_HEIST;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const MOUNTAIN: &str = names::MOUNTAIN;

const fn mode(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

/// The ability triggers for each creature and each combat of the turn ([CR 603.7b]): it "will
/// trigger only once ... unless it has a stated duration, such as “this turn.”"
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
pub const EACH_CREATURE: &[Scenario] = &[
    Scenario::new("Great Train Heist makes a tapped Treasure for each creature that hits")
        .interaction(&[ELVES])
        .battlefield(P0, &[BEARS, ELVES, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[HEIST])
        .actions(&[
            ME.casts(HEIST),
            mode(2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELVES),
            ME.chooses(DecisionKind::TriggerOrder, HEIST),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.tapped(TREASURE_TOKEN, 2),
        ]),
    Scenario::new("Great Train Heist untaps the attackers for one more combat phase")
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[HEIST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            ME.casts(HEIST),
            mode(0),
            Resolve,
            ME.tapped(BEARS, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
];

/// "That player" is the one opponent chosen: the damage dealt to the other makes nothing.
pub const ONE_OPPONENT: &[Scenario] =
    &[
        Scenario::new("Great Train Heist watches the chosen opponent and not the other")
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
            .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
            .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
            .interaction(&[
                ELVES,
                names::ADELINE_RESPLENDENT_CATHAR,
                names::URZA_LORD_HIGH_ARTIFICER,
                names::REKI_THE_HISTORY_OF_KAMIGAWA,
            ])
            .battlefield(P0, &[BEARS, ELVES, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[HEIST])
            .actions(&[
                Player(P0).casts(HEIST),
                mode(2),
                Player(P0).targets_player(Player(P2)),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                Player(P0).passes(),
                Player(P0).attacks_with(BEARS),
                Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                Player(P0).attacks_with(ELVES),
                Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(38),
                Player(P2).life(39),
                Player(P0).tapped(TREASURE_TOKEN, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(HEIST, EACH_CREATURE), (HEIST, ONE_OPPONENT)];
