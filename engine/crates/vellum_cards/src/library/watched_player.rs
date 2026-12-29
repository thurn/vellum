//! A delayed triggered ability with a stated duration about one player its spell chose
//! ([`vellum_card::effect::build::grant_trigger_about`]), and one on that player's next end step
//! or next spell ([`vellum_card::effect::build::delay_about`]). Such an ability may also last until
//! the end of that player's next turn ([`vellum_card::Duration::EndOfTheirNextTurn`]).

use vellum_card::CounterKind::Rad;
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::tokens::TREASURE_TOKEN;
use crate::{names, props};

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

const FARAMIR: &str = names::FARAMIR_PRINCE_OF_ITHILIEN;
const SOLDIER: &str = "Human Soldier Token";
const JACE: &str = props::PLANESWALKER.card;
const PLAINS: &str = names::PLAINS;

/// "Choose an opponent. At the beginning of that player's next end step, you draw a card if they
/// didn't attack you that turn. Otherwise, create three 1/1 white Human Soldier creature tokens."
const THEIR_END_STEP: &[Scenario] = &[
    Scenario::new("Faramir draws a card when the chosen opponent didn't attack")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[FARAMIR])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            advance_to(2, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(SOLDIER, 0),
        ]),
    Scenario::new("Faramir makes three Soldiers when the chosen opponent attacked")
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(P0, &[Permanent::new(FARAMIR).tapped()])
        .battlefield(P1, &[BEARS])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            advance_to(2, TurnStep::End),
            ME.life(18),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.controls(SOLDIER, 3),
        ]),
    Scenario::new("An attack on a planeswalker doesn't attack Faramir's controller")
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(P0, &[Permanent::new(FARAMIR).tapped()])
        .battlefield(P0, &[JACE])
        .battlefield(P1, &[BEARS])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::Card { card: JACE }),
            advance_to(2, TurnStep::End),
            ME.life(20),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(SOLDIER, 0),
        ]),
];

/// The ability waits for the end step of the opponent chosen, past the other one's, and the
/// other's attack doesn't count.
const ONE_OPPONENTS_END_STEP: &[Scenario] =
    &[
        Scenario::new("Faramir waits for the end step of the chosen opponent and not the other's")
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PostcombatMain)
            .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
            .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
            .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
            .interaction(&[
                names::ADELINE_RESPLENDENT_CATHAR,
                names::URZA_LORD_HIGH_ARTIFICER,
                names::REKI_THE_HISTORY_OF_KAMIGAWA,
            ])
            .permanents(P0, &[Permanent::new(FARAMIR).tapped()])
            .battlefield(P1, &[BEARS])
            .library(P0, &[PLAINS, PLAINS, PLAINS])
            .library(P1, &[PLAINS, PLAINS, PLAINS])
            .library(P2, &[PLAINS, PLAINS, PLAINS])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                Player(P0).chooses_player(Player(P2)),
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(BEARS),
                Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                advance_to(3, TurnStep::Upkeep),
                Player(P0).life(38),
                Player(P0).has_cards(Zone::Hand, 0),
                Player(P0).controls(SOLDIER, 0),
                advance_to(3, TurnStep::End),
                Resolve,
                Player(P0).has_cards(Zone::Hand, 1),
                Player(P0).controls(SOLDIER, 0),
            ]),
    ];

const CHANCELLOR: &str = names::CHANCELLOR_OF_THE_ANNEX;
const HOLE: &str = props::ARTIFACT.card;

/// An opening hand of spells that cost {W} and lands.
const SPELLS: &[&str] = &[
    HOLE, HOLE, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
];

const fn keep(player: Seat) -> Action {
    Action::answer(player, DecisionKind::KeepOrMulligan, Pick::Keep)
}

/// "When each opponent casts their first spell of the game": an ability made before the first turn
/// for each opponent, each of which triggers once.
const EACH_OPPONENTS_FIRST_SPELL: &[Scenario] = &[Scenario::new(
    "a revealed Chancellor of the Annex counters the first spell of each of two opponents",
)
.seats(3)
.format(GameFormat::Commander)
.pregame(P0)
.command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
.command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
.command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
.interaction(&[
    names::ADELINE_RESPLENDENT_CATHAR,
    names::URZA_LORD_HIGH_ARTIFICER,
    names::REKI_THE_HISTORY_OF_KAMIGAWA,
])
.library(
    P0,
    &[
        CHANCELLOR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
    ],
)
.library(P1, SPELLS)
.library(P2, SPELLS)
.actions(&[
    keep(P0),
    keep(P1),
    keep(P2),
    Player(P0).picks_up_to(CHANCELLOR),
    advance_to(1, TurnStep::PrecombatMain),
    Player(P0).plays(PLAINS),
    advance_to(2, TurnStep::PrecombatMain),
    Player(P1).plays(PLAINS),
    Player(P1).casts(HOLE),
    stack(2),
    Resolve,
    Player(P1).has(Zone::Graveyard, HOLE, 1),
    advance_to(3, TurnStep::PrecombatMain),
    Player(P2).plays(PLAINS),
    Player(P2).casts(HOLE),
    stack(2),
    Resolve,
    Player(P2).has(Zone::Graveyard, HOLE, 1),
    advance_to(4, TurnStep::PrecombatMain),
    Player(P0).plays(PLAINS),
    advance_to(5, TurnStep::PrecombatMain),
    Player(P1).casts(HOLE),
    stack(1),
    Resolve,
    Player(P1).controls(HOLE, 1),
])];

const LAUNCHER: &str = names::NUKA_NUKE_LAUNCHER;
const FOREST: &str = names::FOREST;
const DISENCHANT: &str = names::DISENCHANT;
const EATER: &str = names::EATER_OF_DAYS;
/// Which of Nuka-Nuke Launcher's abilities is its equip ability.
const EQUIP: u8 = 2;

/// "Whenever equipped creature attacks, until the end of defending player's next turn, that player
/// gets two rad counters whenever they cast a spell."
const UNTIL_THEIR_NEXT_TURN_ENDS: &[Scenario] = &[
    Scenario::new("The defending player gets rad counters for each spell through their next turn")
        .interaction(&[ELVES])
        .battlefield(P0, &[LAUNCHER, BEARS, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[ELVES])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[ELVES, ELVES, ELVES])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 8])
        .actions(&[
            ME.activates(LAUNCHER, EQUIP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            // The attacker's own spell gives nobody a counter.
            ME.casts(ELVES),
            stack(1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(ELVES),
            stack(2),
            Resolve,
            THEM.player_counters(Rad, 2),
            Resolve,
            THEM.casts(ELVES),
            stack(2),
            Resolve,
            THEM.player_counters(Rad, 4),
            Resolve,
            ME.player_counters(Rad, 0),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            // The turn after that is not their next one. Radiation mills four lands first.
            advance_to(4, TurnStep::PrecombatMain),
            Resolve,
            THEM.casts(ELVES),
            stack(1),
            Resolve,
            THEM.player_counters(Rad, 4),
        ]),
    Scenario::new("Spells give rad counters though the Equipment that said so is gone")
        .interaction(&[ELVES, DISENCHANT])
        .battlefield(P0, &[LAUNCHER, BEARS, FOREST, FOREST, FOREST])
        .battlefield(P1, &[PLAINS, PLAINS, FOREST])
        .hand(P1, &[DISENCHANT, ELVES])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 6])
        .actions(&[
            ME.activates(LAUNCHER, EQUIP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(DISENCHANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.player_counters(Rad, 2),
            ME.has(Zone::Graveyard, LAUNCHER, 1),
            advance_to(2, TurnStep::PrecombatMain),
            // Radiation mills two lands.
            Resolve,
            THEM.casts(ELVES),
            stack(2),
            Resolve,
            THEM.player_counters(Rad, 4),
        ]),
    // Two skipped turns never begin, so turns 3, 4 and 5 are all the attacker's and turn 6 is the
    // next one that the defending player takes.
    Scenario::new("A skipped turn is not the defending player's next turn")
        .interaction(&[ELVES, EATER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[LAUNCHER, BEARS, FOREST, FOREST, FOREST])
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[EATER, ELVES])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .actions(&[
            THEM.casts(EATER),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(LAUNCHER, EQUIP),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            Resolve,
            ME.passes(),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(6, TurnStep::PrecombatMain),
            THEM.casts(ELVES),
            stack(2),
            Resolve,
            THEM.player_counters(Rad, 2),
        ]),
];

/// "That player" is the defending player alone, and the turn of the opponent between them and the
/// attacker is not their next turn.
const ONE_DEFENDING_PLAYER: &[Scenario] =
    &[
        Scenario::new("Of two opponents, only the one attacked gets rad counters for their spells")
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
            .battlefield(P0, &[LAUNCHER, BEARS, FOREST, FOREST, FOREST])
            .battlefield(P1, &[FOREST])
            .battlefield(P2, &[FOREST])
            .hand(P1, &[ELVES])
            .hand(P2, &[ELVES])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .library(P2, &[FOREST; 4])
            .actions(&[
                Player(P0).activates(LAUNCHER, EQUIP),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                Player(P0).passes(),
                Player(P0).attacks_with(BEARS),
                Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                Player(P1).casts(ELVES),
                stack(1),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                Player(P2).casts(ELVES),
                stack(2),
                Resolve,
                Player(P2).player_counters(Rad, 2),
                Player(P1).player_counters(Rad, 0),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (HEIST, EACH_CREATURE),
    (HEIST, ONE_OPPONENT),
    (FARAMIR, THEIR_END_STEP),
    (FARAMIR, ONE_OPPONENTS_END_STEP),
    (CHANCELLOR, EACH_OPPONENTS_FIRST_SPELL),
    (LAUNCHER, UNTIL_THEIR_NEXT_TURN_ENDS),
    (LAUNCHER, ONE_DEFENDING_PLAYER),
];
