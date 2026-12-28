//! Najeela, the Blade-Blossom, whose abilities work in any player's combat: a token that the
//! controller of the attacking creature creates attacks a player whom that controller may attack
//! ([CR 508.4]), and a combat phase added right after the one being played ([CR 500.8]).
//!
//! [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
//! [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::library::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::names;

/// A 3/2 Warrior.
pub const NAJEELA: &str = names::NAJEELA_THE_BLADE_BLOSSOM;
/// A 3/1 Warrior with no abilities.
const WARRIOR: &str = names::CLIFFHAVEN_SELL_SWORD;
const TOKEN: &str = "Warrior Token";
const FIVE_COLORS: [&str; 6] = [
    NAJEELA,
    names::PLAINS,
    names::ISLAND,
    names::SWAMP,
    names::MOUNTAIN,
    names::FOREST,
];

/// Each player has cards to draw.
const fn najeela(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &FIVE_COLORS)
        .library(P0, &[names::ISLAND; 4])
        .library(P1, &[names::ISLAND; 4])
}

const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

pub const EXTRA_COMBATS: &[Scenario] = &[
    // The token was never declared as an attacker, so nothing triggers on it. Then 3 + 1 damage
    // with lifelink, and in the second combat 3 + 1 and the 1 of another token.
    najeela("Najeela's token and she attack again in a combat right after the first").actions(&[
        TO_COMBAT,
        ME.passes(),
        ME.attacks_with(NAJEELA),
        stack(1),
        Resolve,
        ME.yes(),
        stack(0),
        ME.controls(TOKEN, 1),
        ME.attacking(TOKEN, 1),
        ME.tapped(TOKEN, 1),
        ME.activates(NAJEELA, 1),
        Resolve,
        ME.tapped(NAJEELA, 0),
        ME.tapped(TOKEN, 0),
        ME.attacking(NAJEELA, 1),
        ME.attacking(TOKEN, 1),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(16),
        ME.life(24),
        TO_COMBAT,
        ME.passes(),
        ME.attacks_with(NAJEELA),
        ME.done_attacking(),
        Resolve,
        ME.yes(),
        ME.controls(TOKEN, 2),
        advance_to(1, TurnStep::PostcombatMain),
        // Najeela kept lifelink, and the new token never had it.
        THEM.life(12),
        ME.life(27),
    ]),
    // Player 1's Warrior attacks player 0, who has player 1 create a token that attacks too.
    najeela("an opponent's Warrior token attacks Najeela's controller")
        .interaction(&[WARRIOR])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[WARRIOR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(WARRIOR),
            stack(1),
            Resolve,
            ME.yes(),
            THEM.controls(TOKEN, 1),
            THEM.attacking(TOKEN, 1),
            ME.controls(TOKEN, 0),
            ME.passes(),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(16),
            THEM.life(20),
        ]),
    // "Untap all attacking creatures": those of the other player, and not Najeela's controller's.
    najeela("Najeela's ability in an opponent's combat gives that opponent the second combat")
        .interaction(&[WARRIOR])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[WARRIOR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(WARRIOR),
            Resolve,
            ME.no(),
            THEM.controls(TOKEN, 0),
            // Player 1 can't respond, so it resolves at once.
            ME.activates(NAJEELA, 1),
            THEM.tapped(WARRIOR, 0),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::EndOfCombat),
            ME.life(17),
            THEM.life(23),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(WARRIOR),
            Resolve,
            ME.no(),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(14),
            THEM.life(26),
        ]),
];

/// The rulings: "The controller of each Warrior token created by Najeela chooses which player or
/// planeswalker it's attacking. The tokens don't have to be attacking the same player or
/// planeswalker as the creature that caused the ability to trigger."
pub const TOKEN_OF_ANOTHER_SEAT: &[Scenario] = &[POD
    .titled("a player whose Warrior attacks one opponent has the token attack Najeela's controller")
    .interaction(&[WARRIOR, ADELINE, URZA, REKI])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[NAJEELA])
    .battlefield(P1, &[WARRIOR])
    .library(P0, &[names::ISLAND; 4])
    .library(P1, &[names::ISLAND; 4])
    .library(P2, &[names::ISLAND; 4])
    .actions(&[
        advance_to(2, TurnStep::BeginningOfCombat),
        Player(P1).passes(),
        Player(P1).attacks_with(WARRIOR),
        attacks(Player(P1), Player(P2)),
        Resolve,
        Player(P0).yes(),
        attacks(Player(P1), Player(P0)),
        Player(P1).attacking(TOKEN, 1),
        Player(P0).answers(DecisionKind::Blocker, Pick::Done),
        advance_to(2, TurnStep::PostcombatMain),
        Player(P0).life(39),
        Player(P2).life(37),
    ])];
