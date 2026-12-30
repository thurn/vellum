//! Blitz that a permanent gives creature spells for their mana cost, and blitz costs that cost less
//! for each time a commander was cast from the command zone ([CR 702.152a], [CR 903.8]).
//!
//! [CR 702.152a]: https://yawgatog.com/resources/magic-rules/#R702152a
//! [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038

use vellum_card::{Castings, FaceIx, TurnStep, Zone};
use vellum_engine::Seat;
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{GameFormat, ME, Resolve, THEM, advance_to, stack};

use crate::names;

const HENZIE: &str = names::HENZIE_TOOLBOX_TORRE;
/// A {3}{R}{R} 5/4 with no abilities.
const FIRE: &str = names::FIRE_ELEMENTAL;
/// A {3}{G}{G} creature that prints "Blitz {4}{G}{G}".
const WARCHIEF: &str = names::WORKSHOP_WARCHIEF;
const MURDER: &str = names::MURDER;
const OFFERING: &str = names::HARMLESS_OFFERING;
/// Two commanders with partner, for {W} and for {0}.
const YOSHIMARU: &str = names::YOSHIMARU_EVER_FAITHFUL;
const ROGRAKH: &str = names::ROGRAKH_SON_OF_ROHGAHH;
/// A commander for {3}{G}.
const CAZUR: &str = names::CAZUR_RUTHLESS_STALKER;
/// The commanders of the other two players.
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// Player 0 casts `card` for the blitz cost a rule change gives.
const fn blitzes(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_keyed(0),
    }
}

/// `player` casts Workshop Warchief for the blitz cost it prints.
const fn blitzes_as_printed(player: Seat) -> Action {
    Action::Cast {
        player,
        card: WARCHIEF,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// P0's turn in a Commander game of three.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P1, &[URZA])
    .command_zone(P2, &[REKI])
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4])
    .library(P2, &[ISLAND; 4]);

const SCENARIOS: &[Scenario] = &[
    Scenario::new("a creature cast for the blitz it is given attacks, is sacrificed and draws")
        .interaction(&[FIRE])
        .battlefield(
            P0,
            &[HENZIE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[FIRE])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            blitzes(FIRE),
            ME.tapped(MOUNTAIN, 5),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FIRE),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            THEM.life(15),
            Resolve,
            ME.has(Zone::Graveyard, FIRE, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(HENZIE, 1),
        ]),
    Scenario::new("a creature with a given blitz that dies early draws, and nothing is sacrificed")
        .interaction(&[FIRE, MURDER])
        .battlefield(
            P0,
            &[HENZIE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[FIRE])
        .hand(P1, &[MURDER])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            blitzes(FIRE),
            Resolve,
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(FIRE),
            Resolve,
            // Its trigger has resolved too, as neither player can respond.
            ME.has(Zone::Graveyard, FIRE, 1),
            ME.has_cards(Zone::Hand, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            ME.has_cards(Zone::Hand, 1),
            ME.controls(HENZIE, 1),
        ]),
    POD.titled("blitz costs less for each cast of the commander, and not for its red mana")
        .interaction(&[URZA, REKI, FIRE])
        .commander(P0, HENZIE)
        .commander_casts(P0, 4)
        .hand(P0, &[FIRE])
        .battlefield(P0, &[HENZIE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[blitzes(FIRE), ME.tapped(MOUNTAIN, 2)]),
    POD.titled("blitz costs less for the casts of both of two commanders")
        .interaction(&[YOSHIMARU, ROGRAKH, URZA, REKI, FIRE])
        .command_zone(P0, &[YOSHIMARU, ROGRAKH])
        .hand(P0, &[FIRE])
        .battlefield(P0, &[HENZIE, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(ROGRAKH),
            Resolve,
            ME.casts(YOSHIMARU),
            Resolve,
            blitzes(FIRE),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            ME.controls(FIRE, 1),
        ]),
    POD.titled("a commander cast for blitz costs its tax beside the reduced blitz cost")
        .interaction(&[CAZUR, URZA, REKI])
        .command_zone(P0, &[CAZUR])
        .commander_casts(P0, 1)
        .battlefield(
            P0,
            &[HENZIE, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .actions(&[
            blitzes(CAZUR),
            ME.tapped(FOREST, 5),
            Resolve,
            ME.controls(CAZUR, 1),
        ]),
    POD.titled("a printed blitz costs less for each cast of the commander too")
        .interaction(&[URZA, REKI, WARCHIEF])
        .commander(P0, HENZIE)
        .commander_casts(P0, 2)
        .hand(P0, &[WARCHIEF])
        .battlefield(
            P0,
            &[HENZIE, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .actions(&[blitzes_as_printed(P0), ME.tapped(FOREST, 4)]),
    POD.titled("an opponent's blitz costs what it did")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[URZA, REKI, WARCHIEF])
        .commander(P0, HENZIE)
        .commander_casts(P0, 2)
        .commander_casts(P1, 1)
        .battlefield(P0, &[HENZIE])
        .hand(P1, &[WARCHIEF])
        .battlefield(
            P1,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .actions(&[blitzes_as_printed(P1), THEM.tapped(FOREST, 6)]),
    Scenario::new("a player who gave Henzie away casts nothing for blitz")
        .interaction(&[FIRE, OFFERING])
        .battlefield(
            P0,
            &[
                HENZIE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[FIRE, OFFERING])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(OFFERING),
            ME.targets(HENZIE),
            Resolve,
            THEM.controls(HENZIE, 1),
            ME.casts(FIRE),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(FIRE, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(HENZIE, SCENARIOS)];
