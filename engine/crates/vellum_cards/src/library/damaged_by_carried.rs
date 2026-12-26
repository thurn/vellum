//! "Whenever a creature dealt damage by that creature dies this turn"
//! ([`vellum_card::Filter::DEALT_DAMAGE_BY_CARRIED`]): a delayed ability that watches what one
//! creature damaged, before or after the ability was made, whether or not that creature is still
//! there. A creature that left and returned is another object
//! ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const TOUCH: &str = names::TOUCH_OF_MOONGLOVE;
const FIGHT: &str = names::PREY_UPON;
const BOLT: &str = names::LIGHTNING_BOLT;
const PYROCLASM: &str = names::PYROCLASM;
const TREASON: &str = names::ACT_OF_TREASON;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

/// A 3/3, which deals the damage.
const GIANT: &str = names::HILL_GIANT;
/// Two 0/4s, which live through the Giant's damage.
const HATCHLING: &str = names::KRAKEN_HATCHLING;
const WALL: &str = names::ANGELIC_WALL;
const BEARS: &str = names::GRIZZLY_BEARS;
const SOLDIER: &str = "Soldier Token";
/// Deals 1 damage once it has been sacrificed.
const FANATIC: &str = names::MOGG_FANATIC;

/// The Giant fights before the spell, so the damage it dealt is older than the ability.
const FOUGHT: Scenario = Scenario::setup()
    .battlefield(
        P0,
        &[
            GIANT, FOREST, FOREST, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS,
        ],
    )
    .battlefield(P1, &[HATCHLING, WALL, BEARS]);

pub const DAMAGED_BY_THAT_CREATURE: &[Scenario] = &[
    FOUGHT
        .titled("Touch of Moonglove counts damage dealt before it was cast")
        .interaction(&[FIGHT, BOLT])
        .hand(P0, &[FIGHT, TOUCH, BOLT])
        .actions(&[
            ME.casts(FIGHT),
            ME.targets(HATCHLING),
            Resolve,
            ME.casts(TOUCH),
            Resolve,
            ME.pt(GIANT, 4, 3),
            ME.casts(BOLT),
            ME.targets(HATCHLING),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
    FOUGHT
        .titled("a creature that died after it dealt the damage is still that creature")
        .interaction(&[FIGHT, BOLT])
        .hand(P0, &[FIGHT, TOUCH, BOLT, BOLT])
        .actions(&[
            ME.casts(FIGHT),
            ME.targets(HATCHLING),
            Resolve,
            ME.casts(TOUCH),
            Resolve,
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            stack(0),
            ME.casts(BOLT),
            ME.targets(HATCHLING),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
    FOUGHT
        .titled("a creature that left and returned is not that creature")
        .interaction(&[CLOUDSHIFT, FIGHT, BOLT])
        .hand(P0, &[TOUCH, CLOUDSHIFT, FIGHT, BOLT])
        .actions(&[
            ME.casts(TOUCH),
            Resolve,
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.casts(FIGHT),
            ME.targets(HATCHLING),
            Resolve,
            ME.casts(BOLT),
            ME.targets(HATCHLING),
            Resolve,
            stack(0),
            THEM.life(20),
        ]),
    FOUGHT
        .titled("two damaged creatures that die at once trigger it twice")
        .interaction(&[FIGHT, PYROCLASM])
        .hand(P0, &[FIGHT, FIGHT, TOUCH, PYROCLASM])
        .actions(&[
            ME.casts(FIGHT),
            ME.targets(HATCHLING),
            Resolve,
            ME.casts(FIGHT),
            ME.targets(WALL),
            Resolve,
            ME.casts(TOUCH),
            Resolve,
            // The Bears die too, but the Giant never damaged them.
            ME.casts(PYROCLASM),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, TOUCH),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(16),
        ]),
    FOUGHT
        .titled("the two creatures of a fight die at once and it still triggers")
        .interaction(&[BOLT, FIGHT])
        .hand(P0, &[TOUCH, BOLT, FIGHT])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(TOUCH),
            Resolve,
            ME.casts(FIGHT),
            Resolve,
            ME.controls(GIANT, 0),
            THEM.controls(GIANT, 0),
            stack(1),
            Resolve,
            THEM.life(18),
            ME.life(20),
        ]),
    FOUGHT
        .titled("the player who last controlled the dead creature loses the life")
        .interaction(&[FIGHT, TREASON, BOLT])
        .hand(P0, &[FIGHT, TOUCH, TREASON, BOLT])
        .actions(&[
            ME.casts(FIGHT),
            ME.targets(HATCHLING),
            Resolve,
            ME.casts(TOUCH),
            Resolve,
            ME.casts(TREASON),
            ME.targets(HATCHLING),
            Resolve,
            ME.casts(BOLT),
            ME.targets(HATCHLING),
            Resolve,
            stack(1),
            Resolve,
            ME.life(18),
            THEM.life(20),
        ]),
    Scenario::new("the last controller of a token that died loses the life")
        .interaction(&[FIGHT, names::RAISE_THE_ALARM])
        .battlefield(P0, &[GIANT, FOREST, SWAMP])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P0, &[TOUCH, FIGHT])
        .hand(P1, &[names::RAISE_THE_ALARM])
        .actions(&[
            ME.passes(),
            THEM.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.casts(TOUCH),
            Resolve,
            ME.casts(FIGHT),
            Resolve,
            THEM.controls(SOLDIER, 1),
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("a creature sacrificed for its own ability is that creature")
        .interaction(&[FANATIC])
        .battlefield(P0, &[FANATIC, SWAMP])
        .battlefield(P1, &[HATCHLING, WALL])
        .hand(P0, &[TOUCH])
        .actions(&[
            ME.casts(TOUCH),
            Resolve,
            ME.activates(FANATIC, 0),
            ME.targets(HATCHLING),
            Resolve,
            THEM.controls(HATCHLING, 0),
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
    FOUGHT
        .titled("the ability ends with the turn")
        .interaction(&[FIGHT, BOLT])
        .hand(P0, &[FIGHT, TOUCH, BOLT, BOLT])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(FIGHT),
            ME.targets(HATCHLING),
            Resolve,
            ME.casts(TOUCH),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            // The damage of the first turn has worn off.
            ME.casts(BOLT),
            ME.targets(HATCHLING),
            Resolve,
            ME.casts(BOLT),
            ME.targets(HATCHLING),
            Resolve,
            THEM.has(Zone::Graveyard, HATCHLING, 1),
            stack(0),
            THEM.life(20),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(TOUCH, DAMAGED_BY_THAT_CREATURE)];
