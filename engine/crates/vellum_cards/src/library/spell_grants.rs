//! An ability that a resolving effect gives a permanent spell, which the permanent it becomes has
//! ([CR 400.7a]): "Effects from spells, activated abilities, and triggered abilities that change
//! the characteristics or controller of a permanent spell on the stack continue to apply to the
//! permanent that spell becomes."
//!
//! [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a

use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const HATCHLING: &str = names::CHERISHED_HATCHLING;
/// A 3/1 Dinosaur for {1}{W} with no abilities.
const COMPANION: &str = names::RAPTOR_COMPANION;
/// A 4/2 Dinosaur for {2}{R} with no abilities.
const FRENZIED: &str = names::FRENZIED_RAPTOR;
const BEAR: &str = props::GREEN_CREATURE.card;
const VANILLA: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const SHOCK: &str = names::SHOCK;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const DOUBLE_MAJOR: &str = names::DOUBLE_MAJOR;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// Puts one of the two Hatchlings' cast triggers on the stack first.
const HATCHLING_FIRST: Action = ME.answers(
    DecisionKind::TriggerOrder,
    Pick::Trigger {
        card: HATCHLING,
        ability: 1,
    },
);

/// "When this creature dies, you may cast Dinosaur spells this turn as though they had flash, and
/// whenever you cast a Dinosaur spell this turn, it gains \"When this creature enters, you may have
/// it fight another target creature.\""
const FIGHTS: &[Scenario] = &[
    Scenario::new("A Dinosaur cast on the opponent's turn enters and fights")
        .interaction(&[COMPANION, SHOCK])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[HATCHLING, PLAINS, PLAINS, MOUNTAIN])
        .hand(P0, &[COMPANION, SHOCK])
        .battlefield(P1, &[BEAR, MOUNTAIN])
        .hand(P1, &[SHOCK])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets(HATCHLING),
            Resolve,
            ME.has(Zone::Graveyard, HATCHLING, 1),
            stack(1),
            Resolve,
            THEM.passes(),
            ME.casts(COMPANION),
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(COMPANION, 1),
            stack(1),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Graveyard, BEAR, 1),
            ME.has(Zone::Graveyard, COMPANION, 1),
        ]),
    Scenario::new("Each Dinosaur spell of the turn gains the ability, and each fight is optional")
        .interaction(&[COMPANION, FRENZIED, SHOCK])
        .battlefield(
            P0,
            &[
                HATCHLING, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[SHOCK, SHOCK, COMPANION, FRENZIED])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(HATCHLING),
            Resolve,
            Resolve,
            ME.casts(COMPANION),
            stack(2),
            Resolve,
            Resolve,
            Resolve,
            ME.no(),
            ME.controls(COMPANION, 1),
            THEM.controls(BEAR, 1),
            ME.casts(FRENZIED),
            stack(2),
            Resolve,
            Resolve,
            ME.targets(BEAR),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Graveyard, BEAR, 1),
            ME.has(Zone::Graveyard, FRENZIED, 1),
            ME.controls(COMPANION, 1),
        ]),
    // Each Hatchling's ability gives the spell an ability of its own (see CR 113.2c).
    Scenario::new("Two Hatchlings that died give the Dinosaur two fights")
        .interaction(&[FRENZIED, SHOCK])
        .battlefield(
            P0,
            &[
                HATCHLING, HATCHLING, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[SHOCK, SHOCK, SHOCK, FRENZIED])
        .battlefield(P1, &[VANILLA, FLIER])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(HATCHLING),
            Resolve,
            Resolve,
            ME.casts(SHOCK),
            ME.targets(HATCHLING),
            Resolve,
            Resolve,
            ME.casts(FRENZIED),
            HATCHLING_FIRST,
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.targets(VANILLA),
            ME.targets(FLIER),
            stack(2),
            Resolve,
            ME.no(),
            Resolve,
            ME.yes(),
            stack(0),
            THEM.controls(FLIER, 1),
            THEM.has(Zone::Graveyard, VANILLA, 1),
            ME.has(Zone::Graveyard, FRENZIED, 1),
        ]),
    Scenario::new("A creature spell that is no Dinosaur gains nothing")
        .interaction(&[SHOCK])
        .battlefield(P0, &[HATCHLING, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[SHOCK, BEAR])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(HATCHLING),
            Resolve,
            Resolve,
            ME.casts(BEAR),
            stack(1),
            Resolve,
            stack(0),
            ME.controls(BEAR, 1),
            THEM.controls(BEAR, 1),
        ]),
    // The copy is made on the stack, not cast (see CR 707.10), and what the spell gained is no
    // copiable value of it (see CR 707.2).
    Scenario::new("A copy of the Dinosaur spell has no fight")
        .interaction(&[COMPANION, SHOCK, DOUBLE_MAJOR])
        .battlefield(P0, &[HATCHLING, MOUNTAIN, PLAINS, PLAINS, FOREST, ISLAND])
        .hand(P0, &[SHOCK, COMPANION, DOUBLE_MAJOR])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(HATCHLING),
            Resolve,
            Resolve,
            ME.casts(COMPANION),
            Resolve,
            stack(1),
            ME.casts(DOUBLE_MAJOR),
            Resolve,
            stack(2),
            Resolve,
            ME.token_pt(COMPANION, 3, 1),
            stack(1),
            Resolve,
            ME.controls(COMPANION, 2),
            ME.targets(BEAR),
            stack(1),
            Resolve,
            ME.no(),
            THEM.controls(BEAR, 1),
        ]),
    // The cast trigger is still on the stack as the spell leaves it, and finds nothing to give
    // the ability to. The same card, cast again, gains it once, from its own cast.
    Scenario::new("A Dinosaur spell countered before the cast trigger resolves gains nothing")
        .interaction(&[COMPANION, SHOCK])
        .battlefield(P0, &[HATCHLING, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS])
        .hand(P0, &[SHOCK, SHOCK, COMPANION])
        .battlefield(P1, &[BEAR, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(HATCHLING),
            Resolve,
            Resolve,
            ME.casts(COMPANION),
            stack(2),
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, COMPANION, 1),
            stack(1),
            Resolve,
            stack(0),
            THEM.controls(BEAR, 1),
        ]),
    Scenario::new("A Dinosaur spell cast the next turn gains nothing")
        .interaction(&[COMPANION, SHOCK])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[HATCHLING, PLAINS, PLAINS])
        .hand(P0, &[COMPANION])
        .library(P0, &[PLAINS; 2])
        .battlefield(P1, &[BEAR, MOUNTAIN])
        .hand(P1, &[SHOCK])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets(HATCHLING),
            Resolve,
            Resolve,
            // Two Plains are untapped, but passing is all there is to do before the main phase.
            advance_to(3, TurnStep::Upkeep),
            ME.deciding(DecisionKind::Priority, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(COMPANION),
            stack(1),
            Resolve,
            stack(0),
            ME.controls(COMPANION, 1),
            THEM.controls(BEAR, 1),
        ]),
    // The Dinosaur that comes back is a new object that nobody cast (see CR 400.7), so it has no
    // ability as it enters. The one that left can't fight either, so nothing is dealt damage.
    Scenario::new("A Dinosaur that is exiled and returned doesn't fight")
        .interaction(&[COMPANION, SHOCK, CLOUDSHIFT])
        .battlefield(P0, &[HATCHLING, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[SHOCK, SHOCK, COMPANION, CLOUDSHIFT])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(HATCHLING),
            Resolve,
            Resolve,
            ME.casts(COMPANION),
            Resolve,
            Resolve,
            ME.casts(CLOUDSHIFT),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.controls(COMPANION, 1),
            THEM.controls(BEAR, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(HATCHLING, FIGHTS)];
