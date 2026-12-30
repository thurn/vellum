//! What happened earlier in the turn, as two cards remember it: the greatest mana value among the
//! cards put into exile while a permanent watched (`vellum_card`'s
//! `Amount::GreatestExiledThisTurn`), and which players a player attacked with a creature of a kind
//! (`Condition::AttackedPlayerThisTurnWith`).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack, wins};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

/// "Note the mana value of each card as it's put into exile. Bell Borca's power is equal to the
/// greatest number noted for it this turn."
const BELL: &str = names::BELL_BORCA_SPECTRAL_SERGEANT;
/// "Other Assassins you control get +1/+1. Whenever a player loses the game, if they were attacked
/// this turn by an Assassin you controlled, you win the game." A 4/4 Assassin.
const RAMSES: &str = names::RAMSES_ASSASSIN_LORD;
/// "Exile target creature. Its controller gains life equal to its power."
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
/// "Exile target creature you control, then return that card to the battlefield under your
/// control."
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const BOLT: &str = names::LIGHTNING_BOLT;
/// {2}{G}.
const COURSER: &str = names::CENTAUR_COURSER;
/// {1}{G}, a 2/2 that is no Assassin.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 1/1 Assassin.
const ROYAL_ASSASSIN: &str = names::ROYAL_ASSASSIN;
/// {X}{R}.
const FIREBALL: &str = names::FIREBALL;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const WALKER: &str = props::PLANESWALKER.card;

/// Bell Borca and what exiles two creatures.
const TWO_EXILED: Scenario = Scenario::setup()
    .interaction(&[SWORDS])
    .battlefield(P0, &[BELL, PLAINS, PLAINS, PLAINS])
    .battlefield(P1, &[COURSER, BEARS])
    .hand(P0, &[SWORDS, SWORDS]);

const EXILED: &[Scenario] = &[
    TWO_EXILED
        .titled("a card of lesser mana value exiled later changes nothing, and the turn ends it")
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.pt(BELL, 0, 5),
            ME.casts(SWORDS),
            ME.targets(COURSER),
            Resolve,
            ME.pt(BELL, 3, 5),
            ME.casts(SWORDS),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BELL, 3, 5),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(BELL, 0, 5),
        ]),
    TWO_EXILED
        .titled("a card of greater mana value exiled later is the greatest number noted")
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BELL, 2, 5),
            ME.casts(SWORDS),
            ME.targets(COURSER),
            Resolve,
            ME.pt(BELL, 3, 5),
        ]),
    // It was not on the battlefield as its own card was put into exile, and the permanent that
    // returned is a new object (see CR 400.7). That it has lost an earlier note too, which neither
    // oracle does, is a test of `vellum_rules_tests` (`turn_notes`).
    Scenario::new("Bell Borca exiled and returned has not noted its own mana value")
        .interaction(&[CLOUDSHIFT])
        .battlefield(P0, &[BELL, PLAINS, PLAINS])
        .hand(P0, &[CLOUDSHIFT])
        .actions(&[
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.controls(BELL, 1),
            ME.pt(BELL, 0, 5),
        ]),
    // CR 202.3e: X is 0 in exile.
    Scenario::new("the X of a card in exile is 0, and an opponent's Bell Borca notes it too")
        .interaction(&[FIREBALL])
        .at(1, P1, TurnStep::End)
        .battlefield(P0, &[BELL, MOUNTAIN])
        .battlefield(P1, &[BELL])
        .library(P0, &[FIREBALL, PLAINS])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Exile, FIREBALL, 1),
            ME.pt(BELL, 1, 5),
            THEM.pt(BELL, 1, 5),
        ]),
];

const HERO: Player = Player(P0);

/// P0 has Ramses, a 2/2 that is no Assassin and a Lightning Bolt in a game of three.
const HUNT: Scenario = POD
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .battlefield(P0, &[RAMSES, BEARS, MOUNTAIN])
    .hand(P0, &[BOLT]);

const TO_ATTACKERS: [Action; 2] = [advance_to(1, TurnStep::BeginningOfCombat), HERO.passes()];

/// Each game goes on between the other two players once one has lost, so the trigger resolves (see
/// CR 104.2a).
const LOST: &[Scenario] = &[
    HUNT.titled("a player who loses to an Assassin's combat damage was attacked by it")
        .life(P1, 4)
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            HERO.attacks_with(RAMSES),
            attacks(HERO, Player(P1)),
            HERO.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Player(P2).life(40),
            Resolve,
            wins(HERO),
        ]),
    HUNT.titled("a player an Assassin attacked may lose later in the turn for another reason")
        .life(P1, 7)
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            HERO.attacks_with(RAMSES),
            attacks(HERO, Player(P1)),
            HERO.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(3),
            HERO.casts(BOLT),
            HERO.targets_player(Player(P1)),
            Resolve,
            Resolve,
            wins(HERO),
        ]),
    // See CR 508.6: the attack was declared, whatever has become of the creature since.
    HUNT.titled("the Assassin that attacked the player may have left before the player loses")
        .interaction(&[ADELINE, URZA, REKI, BOLT, SWORDS, ROYAL_ASSASSIN])
        .battlefield(P0, &[RAMSES, ROYAL_ASSASSIN, MOUNTAIN, PLAINS])
        .hand(P0, &[BOLT, SWORDS])
        .life(P1, 5)
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            HERO.attacks_with(ROYAL_ASSASSIN),
            attacks(HERO, Player(P1)),
            HERO.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(3),
            HERO.casts(SWORDS),
            HERO.targets(ROYAL_ASSASSIN),
            Resolve,
            HERO.has(Zone::Exile, ROYAL_ASSASSIN, 1),
            HERO.casts(BOLT),
            HERO.targets_player(Player(P1)),
            Resolve,
            Resolve,
            wins(HERO),
        ]),
    HUNT.titled("a player attacked only by a creature that is no Assassin loses alone")
        .life(P1, 2)
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            HERO.attacks_with(BEARS),
            attacks(HERO, Player(P1)),
            HERO.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            stack(0),
            Player(P2).life(40),
        ]),
    HUNT.titled("a player who was not attacked loses alone though an Assassin attacked another")
        .life(P2, 3)
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            HERO.attacks_with(RAMSES),
            attacks(HERO, Player(P1)),
            HERO.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(36),
            HERO.casts(BOLT),
            HERO.targets_player(Player(P2)),
            Resolve,
            stack(0),
            Player(P1).life(36),
        ]),
    HUNT.titled("an Assassin that attacked a player's planeswalker did not attack the player")
        .battlefield(P1, &[WALKER])
        .life(P1, 3)
        .actions(&[
            TO_ATTACKERS[0],
            TO_ATTACKERS[1],
            HERO.attacks_with(RAMSES),
            HERO.chooses(DecisionKind::AttackTarget, WALKER),
            HERO.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            HERO.casts(BOLT),
            HERO.targets_player(Player(P1)),
            Resolve,
            stack(0),
            Player(P2).life(40),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(BELL, EXILED), (RAMSES, LOST)];
