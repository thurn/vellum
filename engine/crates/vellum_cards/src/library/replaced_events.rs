//! Replacements of how many cards are milled, how much life is gained, which tokens are
//! created, how lands enter and how coins come up
//! ([CR 614](https://yawgatog.com/resources/magic-rules/#R614)).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const WATER_CRYSTAL: &str = names::THE_WATER_CRYSTAL;
const WIND_CRYSTAL: &str = names::THE_WIND_CRYSTAL;
const QUINA: &str = names::QUINA_QU_GOURMET;
const MINSTREL: &str = names::THE_WANDERING_MINSTREL;
const EDGAR: &str = names::EDGAR_KING_OF_FIGARO;
const FROG: &str = "Frog Token";
const SOLDIER: &str = "Soldier Token";
const WARRIOR: &str = "Warrior Token";

/// "If an opponent would mill one or more cards, they mill that many cards plus four instead."
/// Dream Twist has its target mill three cards: the opponent mills seven, and the controller of
/// the replacement three.
pub const MILLING_MORE: &[Scenario] = &[
    Scenario::new("an opponent who would mill three cards mills seven")
        .interaction(&[names::DREAM_TWIST])
        .battlefield(P0, &[WATER_CRYSTAL, names::ISLAND])
        .hand(P0, &[names::DREAM_TWIST])
        .library(P1, &[names::ISLAND; 10])
        .actions(&[
            ME.casts(names::DREAM_TWIST),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, names::ISLAND, 7),
            THEM.has_cards(Zone::Library, 3),
        ]),
    Scenario::new("the controller of the replacement mills no more cards")
        .interaction(&[names::DREAM_TWIST])
        .battlefield(P0, &[WATER_CRYSTAL, names::ISLAND])
        .hand(P0, &[names::DREAM_TWIST])
        .library(P0, &[names::ISLAND; 10])
        .actions(&[
            ME.casts(names::DREAM_TWIST),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, names::ISLAND, 3),
            ME.has_cards(Zone::Library, 7),
        ]),
];

/// "If you would gain life, you gain twice that much life instead." It doubles the life an
/// effect gives and the life lifelink gives ([CR 119.10](https://yawgatog.com/resources/magic-rules/#R11910)).
pub const GAINING_TWICE: &[Scenario] = &[
    Scenario::new("an effect that gives 2 life gives 4")
        .interaction(&[names::ADVENTURERS_INN])
        .battlefield(P0, &[WIND_CRYSTAL])
        .hand(P0, &[names::ADVENTURERS_INN])
        .actions(&[ME.plays(names::ADVENTURERS_INN), Resolve, ME.life(24)]),
    Scenario::new("2 damage dealt with lifelink gives 4 life")
        .battlefield(
            P0,
            &[
                WIND_CRYSTAL,
                props::VANILLA.card,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.activates(WIND_CRYSTAL, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(props::VANILLA.card),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            ME.life(24),
        ]),
];

/// "If one or more tokens would be created under your control, those tokens plus a 1/1 green
/// Frog creature token are created instead." The effect creates one Frog however many tokens
/// it creates. The Frog enters tapped and attacking when the others do, and what the effect
/// later does to its tokens it does to the Frog too.
pub const ONE_MORE_TOKEN: &[Scenario] = &[
    Scenario::new("two Soldiers are created with one Frog")
        .interaction(&[names::RAISE_THE_ALARM])
        .battlefield(P0, &[QUINA, names::PLAINS, names::PLAINS])
        .hand(P0, &[names::RAISE_THE_ALARM])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.controls(FROG, 1),
        ]),
    Scenario::new("a Frog created with attacking Warriors attacks and is sacrificed with them")
        .interaction(&[names::DALKOVAN_PACKBEASTS])
        .battlefield(P0, &[QUINA, names::DALKOVAN_PACKBEASTS])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::DALKOVAN_PACKBEASTS),
            ME.done_attacking(),
            Resolve,
            ME.controls(WARRIOR, 3),
            ME.controls(FROG, 1),
            ME.attacking(FROG, 1),
            ME.tapped(FROG, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(WARRIOR, 0),
            ME.controls(FROG, 0),
            THEM.life(16),
        ]),
];

/// With an effect that doubles tokens, the player whose tokens they are chooses which applies
/// first ([CR 616.1](https://yawgatog.com/resources/magic-rules/#R6161)): doubling last
/// doubles the Frog too.
pub const DOUBLED_WITH_THE_FROG: &[Scenario] =
    &[
        Scenario::new("a Frog added before the tokens are doubled is doubled")
            .interaction(&[names::RAISE_THE_ALARM, names::PARALLEL_LIVES])
            .battlefield(
                P0,
                &[QUINA, names::PARALLEL_LIVES, names::PLAINS, names::PLAINS],
            )
            .hand(P0, &[names::RAISE_THE_ALARM])
            .actions(&[
                ME.casts(names::RAISE_THE_ALARM),
                Resolve,
                ME.picks(QUINA),
                ME.controls(SOLDIER, 4),
                ME.controls(FROG, 2),
            ]),
    ];

/// "Lands you control enter untapped." It undoes a land's own "enters tapped" and an effect
/// that puts a land onto the battlefield tapped, and no life is asked for a land that may enter
/// untapped for 2 life.
pub const LANDS_ENTER_UNTAPPED: &[Scenario] = &[
    Scenario::new("a land that enters tapped enters untapped")
        .interaction(&[names::RABANASTRE_ROYAL_CITY])
        .battlefield(P0, &[MINSTREL])
        .hand(P0, &[names::RABANASTRE_ROYAL_CITY])
        .actions(&[
            ME.plays(names::RABANASTRE_ROYAL_CITY),
            ME.controls(names::RABANASTRE_ROYAL_CITY, 1),
            ME.tapped(names::RABANASTRE_ROYAL_CITY, 0),
        ]),
    Scenario::new("a land an effect puts onto the battlefield tapped enters untapped")
        .interaction(&[names::EVOLVING_WILDS])
        .battlefield(P0, &[MINSTREL, names::EVOLVING_WILDS])
        .library(P0, &[names::FOREST, names::FOREST])
        .actions(&[
            ME.activates(names::EVOLVING_WILDS, 0),
            Resolve,
            ME.picks_up_to(names::FOREST),
            ME.controls(names::FOREST, 1),
            ME.tapped(names::FOREST, 0),
        ]),
    Scenario::new("a land that asks 2 life to enter untapped enters untapped for none")
        .interaction(&[names::SACRED_FOUNDRY])
        .battlefield(P0, &[MINSTREL])
        .hand(P0, &[names::SACRED_FOUNDRY])
        .actions(&[
            ME.plays(names::SACRED_FOUNDRY),
            ME.controls(names::SACRED_FOUNDRY, 1),
            ME.tapped(names::SACRED_FOUNDRY, 0),
            ME.life(20),
        ]),
];

/// "The first time you flip one or more coins each turn, those coins come up heads and you win
/// those flips." The seed is one whose first coin comes up tails, so Mana Crypt would deal 3
/// damage. A second flip in the same turn is that coin, and it is lost.
pub const FIRST_FLIP_WON: &[Scenario] = &[
    Scenario::new("the first flip of the turn is won")
        .interaction(&[names::MANA_CRYPT])
        .seed(LOST_SEED)
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[EDGAR, names::MANA_CRYPT])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            ME.passes(),
            ME.life(20),
            THEM.life(20),
        ]),
    Scenario::new("the second flip of the turn is not")
        .interaction(&[names::MANA_CRYPT])
        .seed(LOST_SEED)
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[EDGAR, names::MANA_CRYPT, names::MANA_CRYPT])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(2),
            Resolve,
            ME.life(20),
            Resolve,
            ME.life(17),
        ]),
];

const LOST_SEED: u64 = 2;

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WATER_CRYSTAL, MILLING_MORE),
    (WIND_CRYSTAL, GAINING_TWICE),
    (QUINA, ONE_MORE_TOKEN),
    (QUINA, DOUBLED_WITH_THE_FROG),
    (MINSTREL, LANDS_ENTER_UNTAPPED),
    (EDGAR, FIRST_FLIP_WON),
];
