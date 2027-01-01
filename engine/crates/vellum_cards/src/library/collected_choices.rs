//! One answer for each player, recorded before any of them is acted on
//! ([`vellum_card::ChoiceEffect::CollectOptions`]): what each opponent chooses for themselves, what
//! the controller chooses for everyone, and what each opponent may do. Also a process repeated for
//! each opponent, and "you and those players" of an attack on several
//! ([`vellum_card::Players::YouAndAttacked`]).

use vellum_engine::decision::DecisionKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, P3, P4, P5, Permanent, Scenario};
use vellum_scenario_types::{Action, Pick, Player, Resolve, advance_to};

use crate::{names, props};

const MASTER: &str = names::MASTER_OF_CEREMONIES;
const RACKET: &str = names::PROTECTION_RACKET;
const WILL: &str = names::WILL_THE_WISE;
const JUDGMENT: &str = names::ZNDRSPLTS_JUDGMENT;
const MANEUVER: &str = names::VIRTUSS_MANEUVER;
const ZURZOTH: &str = names::ZURZOTH_CHAOS_RIDER;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const ANGEL: &str = names::SERRA_ANGEL;
const BOLT: &str = names::LIGHTNING_BOLT;
const FIEND: &str = names::TORCH_FIEND;
const WALKER: &str = props::PLANESWALKER.card;
const RECALL: &str = names::ANCESTRAL_RECALL;
const DEVIL: &str = "Devil Token";
const TREASURE: &str = "Treasure Token";
const CITIZEN: &str = "Citizen Token";
const CLUE: &str = "Clue Token";

/// The places of the options that Master of Ceremonies lists.
const MONEY: u8 = 0;
const FRIENDS: u8 = 1;
const SECRETS: u8 = 2;

/// The places of the options that Zndrsplt's Judgment lists.
const FRIEND: u8 = 0;
const FOE: u8 = 1;

const ME: Player = Player(P0);
const SECOND: Player = Player(P1);
const THIRD: Player = Player(P2);

/// Three players at the end of the turn before the first one's, each with cards to draw.
const BEFORE_UPKEEP: Scenario = Scenario::new("before upkeep")
    .seats(3)
    .at(3, P2, TurnStep::End)
    .library(P0, &[names::PLAINS; 9])
    .library(P1, &[names::ISLAND; 9])
    .library(P2, &[names::FOREST; 9]);

/// Three players in the first one's main phase, each with cards to draw.
const MAIN: Scenario = Scenario::new("main")
    .seats(3)
    .at(4, P0, TurnStep::PrecombatMain)
    .library(P0, &[names::PLAINS; 9])
    .library(P1, &[names::ISLAND; 9])
    .library(P2, &[names::FOREST; 9]);

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// The game stops next in the main phase, after the controller's draw. The rewards are given for each player who chose them, so a reward that two opponents chose gives
/// the controller two.
const REWARDS: &[Scenario] = &[
    BEFORE_UPKEEP
        .titled(
            "Master of Ceremonies rewards its controller once for each opponent who chose money",
        )
        .battlefield(P0, &[MASTER])
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            SECOND.chooses_number(MONEY),
            THIRD.chooses_number(MONEY),
            ME.controls(TREASURE, 2),
            SECOND.controls(TREASURE, 1),
            THIRD.controls(TREASURE, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    BEFORE_UPKEEP
        .titled("Master of Ceremonies gives each opponent only the reward they chose")
        .battlefield(P0, &[MASTER])
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            SECOND.chooses_number(SECRETS),
            THIRD.chooses_number(FRIENDS),
            ME.controls(CITIZEN, 1),
            SECOND.controls(CITIZEN, 0),
            THIRD.controls(CITIZEN, 1),
            ME.has_cards(Zone::Hand, 2),
            SECOND.has_cards(Zone::Hand, 1),
            THIRD.has_cards(Zone::Hand, 0),
            ME.controls(TREASURE, 0),
        ]),
];

/// Each opponent is asked about a card of their own, the next one from the top.
const RACKETS: &[Scenario] = &[
    BEFORE_UPKEEP
        .titled("Protection Racket reveals a new card for each opponent in turn order")
        .battlefield(P0, &[RACKET])
        .library(P0, &[ANGEL, BEARS, GIANT, names::PLAINS])
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            SECOND.yes(),
            THIRD.no(),
            SECOND.life(15),
            THIRD.life(20),
            ME.has(Zone::Exile, ANGEL, 1),
            ME.has(Zone::Hand, BEARS, 1),
            // The draw of the turn took the next card.
            ME.has(Zone::Hand, GIANT, 1),
        ]),
    BEFORE_UPKEEP
        .titled("Protection Racket doesn't ask an opponent who has too little life to pay")
        .life(P1, 4)
        .battlefield(P0, &[RACKET])
        .library(P0, &[ANGEL, BEARS, GIANT, names::PLAINS])
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            THIRD.yes(),
            SECOND.life(4),
            THIRD.life(18),
            ME.has(Zone::Hand, ANGEL, 1),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
];

/// The controller counts the opponents who investigated, not the Clues they made.
const INVESTIGATIONS: &[Scenario] = &[
    MAIN.titled("Will the Wise investigates once more than the opponents who chose to")
        .battlefield(P0, &[names::PLAINS, names::SWAMP])
        .hand(P0, &[WILL])
        .actions(&[
            ME.casts(WILL),
            Resolve,
            Resolve,
            SECOND.yes(),
            THIRD.no(),
            SECOND.controls(CLUE, 1),
            THIRD.controls(CLUE, 0),
            ME.controls(CLUE, 2),
            SECOND.life(20),
            THIRD.life(19),
        ]),
    MAIN.titled("Will the Wise counts an opponent who makes two Clues at once as one")
        .interaction(&[BOLT, names::PARALLEL_LIVES])
        .battlefield(P0, &[WILL, names::MOUNTAIN])
        .battlefield(P1, &[names::PARALLEL_LIVES])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(WILL),
            Resolve,
            Resolve,
            SECOND.yes(),
            THIRD.yes(),
            SECOND.controls(CLUE, 2),
            THIRD.controls(CLUE, 1),
            ME.controls(CLUE, 3),
        ]),
    // Kambal copies each of the tokens that entered together, and only once each turn: two
    // copies say that both opponents' Clues entered in one event.
    MAIN.titled("Opponents who accept Will the Wise investigate together")
        .interaction(&[BOLT, names::KAMBAL_PROFITEERING_MAYOR])
        .battlefield(
            P0,
            &[WILL, names::KAMBAL_PROFITEERING_MAYOR, names::MOUNTAIN],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(WILL),
            Resolve,
            Resolve,
            SECOND.yes(),
            THIRD.yes(),
            // The three triggers of P0's own Clues go under the copying one. Forge words
            // the copying ability differently, so the scenario names the other one.
            Action::order_trigger(P0, names::KAMBAL_PROFITEERING_MAYOR, 1),
            Action::order_trigger(P0, names::KAMBAL_PROFITEERING_MAYOR, 1),
            Action::order_trigger(P0, names::KAMBAL_PROFITEERING_MAYOR, 1),
            Resolve,
            SECOND.controls(CLUE, 1),
            THIRD.controls(CLUE, 1),
            ME.controls(CLUE, 5),
        ]),
];

/// The controller says what each player is, themselves among them, and every friend acts before any
/// foe does.
const JUDGMENTS: &[Scenario] = &[
    MAIN.titled("Zndrsplt's Judgment has its controller choose friend for an opponent")
        .battlefield(P0, &[names::ISLAND; 5])
        .permanents(P0, &[Permanent::new(ANGEL)])
        .battlefield(P1, &[BEARS, GIANT])
        .battlefield(P2, &[BEARS, GIANT])
        .hand(P0, &[JUDGMENT])
        .actions(&[
            ME.casts(JUDGMENT),
            Resolve,
            ME.chooses_number(FOE),
            ME.chooses_number(FRIEND),
            ME.chooses_number(FOE),
            SECOND.picks(GIANT),
            THIRD.picks(BEARS),
            ME.has(Zone::Hand, ANGEL, 1),
            SECOND.controls(GIANT, 2),
            SECOND.controls(BEARS, 1),
            THIRD.controls(BEARS, 0),
            THIRD.controls(GIANT, 1),
            THIRD.has(Zone::Hand, BEARS, 1),
        ]),
    MAIN.titled("Zndrsplt's Judgment may call a player with no creature a friend or a foe")
        .battlefield(P0, &[names::ISLAND; 5])
        .battlefield(P2, &[BEARS])
        // A land to play keeps the turn from moving on to the next draw.
        .hand(P0, &[JUDGMENT, names::ISLAND])
        .actions(&[
            ME.casts(JUDGMENT),
            Resolve,
            ME.chooses_number(FRIEND),
            ME.chooses_number(FOE),
            ME.chooses_number(FRIEND),
            ME.has_cards(Zone::Hand, 1),
            SECOND.has_cards(Zone::Hand, 0),
            THIRD.controls(BEARS, 2),
        ]),
];

/// Only the players that Devils attack draw and discard, and each opponent's first draw of a turn
/// that is not theirs makes a Devil.
const RIDES: &[Scenario] = &[
    MAIN.titled("Zurzoth, Chaos Rider has only the attacked player draw and discard with you")
        .battlefield(P0, &[ZURZOTH, BEARS])
        .actions(&[
            ME.attacks_with(ZURZOTH),
            attacks(ME, SECOND),
            ME.attacks_with(BEARS),
            attacks(ME, THIRD),
            Resolve,
            ME.has(Zone::Graveyard, names::PLAINS, 1),
            SECOND.has(Zone::Graveyard, names::ISLAND, 1),
            THIRD.has(Zone::Graveyard, names::FOREST, 0),
            Resolve,
            ME.controls(DEVIL, 1),
        ]),
    MAIN.titled("Zurzoth, Chaos Rider still names a player whose attacker has died")
        .interaction(&[BOLT, FIEND])
        .battlefield(P0, &[ZURZOTH, FIEND, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.passes(),
            ME.passes(),
            ME.attacks_with(ZURZOTH),
            attacks(ME, SECOND),
            ME.attacks_with(FIEND),
            attacks(ME, THIRD),
            ME.casts(BOLT),
            ME.targets(FIEND),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, names::PLAINS, 1),
            SECOND.has(Zone::Graveyard, names::ISLAND, 1),
            THIRD.has(Zone::Graveyard, names::FOREST, 1),
        ]),
    MAIN.titled("Zurzoth, Chaos Rider makes nobody draw where Devils attack only a planeswalker")
        .battlefield(P0, &[ZURZOTH])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.attacks_with(ZURZOTH),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(4, TurnStep::PostcombatMain),
            ME.has_cards(Zone::Graveyard, 0),
            SECOND.has(Zone::Graveyard, names::ISLAND, 0),
        ]),
    MAIN.titled("Zurzoth, Chaos Rider sees an opponent draw first on another opponent's turn")
        .interaction(&[RECALL])
        .at(5, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ZURZOTH])
        .battlefield(P1, &[names::ISLAND])
        .battlefield(P2, &[names::ISLAND])
        .hand(P1, &[RECALL])
        .hand(P2, &[RECALL])
        .actions(&[
            SECOND.casts(RECALL),
            SECOND.targets_player(SECOND),
            THIRD.casts(RECALL),
            THIRD.targets_player(THIRD),
            Resolve,
            // Then the draw's trigger, and P1's spell once nobody can respond.
            Resolve,
            SECOND.has_cards(Zone::Hand, 3),
            ME.controls(DEVIL, 1),
        ]),
];

/// The most players a game seats, each named a friend or a foe in turn order.
const MANEUVERS: &[Scenario] =
    &[
        Scenario::new("Virtus's Maneuver has its controller name five opponents friends or foes")
            .seats(6)
            .at(4, P0, TurnStep::PrecombatMain)
            .library(P0, &[names::PLAINS; 9])
            .library(P1, &[names::ISLAND; 9])
            .library(P2, &[names::FOREST; 9])
            .library(P3, &[names::SWAMP; 9])
            .library(P4, &[names::MOUNTAIN; 9])
            .library(P5, &[names::PLAINS; 9])
            .battlefield(P0, &[names::SWAMP; 3])
            .graveyard(P0, &[ANGEL])
            .battlefield(P1, &[BEARS, GIANT])
            .battlefield(P2, &[BEARS])
            .battlefield(P3, &[BEARS])
            .battlefield(P4, &[BEARS])
            .battlefield(P5, &[BEARS])
            .hand(P0, &[MANEUVER])
            .actions(&[
                ME.casts(MANEUVER),
                Resolve,
                ME.chooses_number(FRIEND),
                ME.chooses_number(FOE),
                ME.chooses_number(FOE),
                ME.chooses_number(FRIEND),
                ME.chooses_number(FOE),
                ME.chooses_number(FOE),
                SECOND.picks(GIANT),
                ME.has(Zone::Hand, ANGEL, 1),
                SECOND.controls(BEARS, 1),
                SECOND.controls(GIANT, 0),
                Player(P3).controls(BEARS, 1),
                Player(P5).controls(BEARS, 0),
            ]),
    ];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MASTER, REWARDS),
    (RACKET, RACKETS),
    (WILL, INVESTIGATIONS),
    (JUDGMENT, JUDGMENTS),
    (MANEUVER, MANEUVERS),
    (ZURZOTH, RIDES),
];
