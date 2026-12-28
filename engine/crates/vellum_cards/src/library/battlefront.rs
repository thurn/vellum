//! The number of opponents a player attacked this turn, over every combat of the turn
//! ([CR 508.6], `vellum_card`'s `Tally::OpponentsAttacked`).
//!
//! [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

/// "Whenever Kurn attacks, you draw X cards and lose X life, where X is the number of opponents you
/// attacked this turn."
const KURN: &str = names::KURN_SON_OF_MOGH;
/// "This spell costs {1} less to cast for each opponent you attacked this turn. Untap all creatures
/// that attacked this turn. After this main phase, there is an additional combat phase followed by
/// an additional main phase."
const OWN_THE_DAY: &str = names::OWN_THE_DAY;
/// "Whenever you attack, for each opponent you attacked this turn, create a tapped and attacking
/// 2/1 red Klingon Warrior creature token with haste."
const RITE: &str = names::RITE_OF_ASCENSION;
const WARRIOR: &str = "Klingon Warrior Token";
/// Own the Day without its first ability.
const ASSAULT: &str = names::RELENTLESS_ASSAULT;

/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;
const MOUNTAIN: &str = names::MOUNTAIN;

const HERO: Player = Player(P0);

/// A game of three in which player 0 has 40 life and enough mana to add a combat.
const THREE_PLAYERS: Scenario = POD
    .interaction(&[ADELINE, URZA, REKI, ASSAULT])
    .library(P0, &[MOUNTAIN; 4])
    .hand(P0, &[ASSAULT]);

/// Kurn attacks in two combats of one turn. His controller loses 1 life for each opponent attacked
/// by then, so what each trigger counted is what they lost.
const OVER_TWO_COMBATS: &[Scenario] = &[
    THREE_PLAYERS
        .titled("an opponent attacked in an earlier combat of the turn still counts")
        .battlefield(P0, &[KURN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            HERO.passes(),
            HERO.attacks_with(KURN),
            attacks(HERO, Player(P1)),
            stack(1),
            Resolve,
            HERO.life(39),
            advance_to(1, TurnStep::PostcombatMain),
            HERO.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            HERO.passes(),
            HERO.attacks_with(KURN),
            attacks(HERO, Player(P2)),
            stack(1),
            Resolve,
            HERO.life(37),
            HERO.has_cards(Zone::Hand, 3),
        ]),
    THREE_PLAYERS
        .titled("an opponent attacked in two combats of the turn counts once")
        .battlefield(P0, &[KURN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            HERO.passes(),
            HERO.attacks_with(KURN),
            attacks(HERO, Player(P1)),
            Resolve,
            HERO.life(39),
            advance_to(1, TurnStep::PostcombatMain),
            HERO.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            HERO.passes(),
            HERO.attacks_with(KURN),
            attacks(HERO, Player(P1)),
            stack(1),
            Resolve,
            HERO.life(38),
            HERO.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("attacking an opponent's planeswalker is not attacking the opponent")
        .interaction(&[ASSAULT])
        .battlefield(P0, &[KURN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WALKER])
        .library(P0, &[MOUNTAIN; 3])
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KURN),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            stack(1),
            Resolve,
            ME.life(20),
            ME.has_cards(Zone::Hand, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has_loyalty(WALKER, 1),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KURN),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            Resolve,
            ME.life(19),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// Own the Day is the one card of the game that asks whom its caster attacked. With one opponent
/// attacked it costs {3}{R}{R}.
const COSTS_LESS: &[Scenario] =
    &[
        Scenario::new("Own the Day costs {1} less after an attack on the one opponent")
            .battlefield(
                P0,
                &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .hand(P0, &[OWN_THE_DAY])
            .actions(&[
                // Pass alone: six mana is too much.
                ME.deciding(DecisionKind::Priority, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.casts(OWN_THE_DAY),
                Resolve,
                ME.tapped(BEARS, 0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
    ];

/// An opponent who has left the game was attacked all the same: Own the Day costs {5}, and Kurn
/// counts both opponents.
const LEFT_THE_GAME: &[Scenario] = &[POD
    .titled("an opponent you attacked who has left the game still counts")
    .interaction(&[ADELINE, URZA, REKI, KURN])
    .battlefield(
        P0,
        &[KURN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
    )
    .library(P0, &[MOUNTAIN; 4])
    .hand(P0, &[OWN_THE_DAY])
    .life(P1, 2)
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        HERO.passes(),
        HERO.attacks_with(KURN),
        attacks(HERO, Player(P1)),
        Resolve,
        HERO.life(39),
        advance_to(1, TurnStep::PostcombatMain),
        HERO.casts(OWN_THE_DAY),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        HERO.passes(),
        // Player 2 is the one player left to attack.
        HERO.attacks_with(KURN),
        Resolve,
        HERO.life(37),
    ])];

/// Player 0 attacks player 1 alone, and a token put onto the battlefield attacking attacks player
/// 2 (see CR 508.4). Two opponents would make two tokens in the second combat.
const TOKEN_NEVER_ATTACKED: &[Scenario] = &[THREE_PLAYERS
    .titled("an opponent attacked only by a token that entered attacking does not count")
    .battlefield(P0, &[RITE, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        HERO.passes(),
        HERO.attacks_with(BEARS),
        attacks(HERO, Player(P1)),
        Resolve,
        attacks(HERO, Player(P2)),
        HERO.controls(WARRIOR, 1),
        advance_to(1, TurnStep::PostcombatMain),
        Player(P1).life(38),
        Player(P2).life(38),
        HERO.casts(ASSAULT),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        HERO.passes(),
        HERO.attacks_with(BEARS),
        attacks(HERO, Player(P1)),
        Resolve,
        attacks(HERO, Player(P1)),
        HERO.controls(WARRIOR, 2),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KURN, OVER_TWO_COMBATS),
    (OWN_THE_DAY, COSTS_LESS),
    (OWN_THE_DAY, LEFT_THE_GAME),
    (RITE, TOKEN_NEVER_ATTACKED),
];
