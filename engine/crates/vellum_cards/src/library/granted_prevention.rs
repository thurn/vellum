//! Prevention of damage by an ability that another object gives a creature ([CR 113.10]): "An
//! effect that adds an ability will state that the object “gains” or “has” that ability, or
//! similar." It is the creature's own ability, so it is about damage to or by that creature.
//!
//! [CR 113.10]: https://yawgatog.com/resources/magic-rules/#R11310

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const CADUCEUS: &str = names::CADUCEUS_STAFF_OF_HERMES;
const SOKRATES: &str = names::SOKRATES_ATHENIAN_TEACHER;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const BALOTH: &str = names::FRENZIED_BALOTH;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

/// "As long as you have 30 or more life, equipped creature ... has ... “Prevent all damage that
/// would be dealt to this creature.”"
const WHILE_LIFE_IS_HIGH: &[Scenario] = &[
    // The first Bolt marks no damage on the Bears, or it would destroy them once the second has
    // made them 2/2 again.
    Scenario::new("Caduceus prevents damage to the creature until its player has less life")
        .interaction(&[BOLT])
        .life(P0, 30)
        .battlefield(
            P0,
            &[
                CADUCEUS, BEARS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, BOLT, BOLT])
        .actions(&[
            ME.activates(CADUCEUS, 2),
            Resolve,
            ME.pt(BEARS, 7, 7),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(27),
            ME.pt(BEARS, 2, 2),
            ME.controls(BEARS, 1),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    // Its ruling: "If the equipped creature is dealt damage at the same time that you gain life
    // ... and your life total becomes 30 or greater as a result, the damage won’t be prevented."
    Scenario::new("damage dealt as lifelink brings its player to 30 life is not prevented")
        .interaction(&[BOLT, GIANT])
        .life(P0, 28)
        .battlefield(P0, &[CADUCEUS, BEARS, PLAINS, PLAINS, MOUNTAIN])
        .battlefield(P1, &[GIANT])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(CADUCEUS, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(30),
            ME.pt(BEARS, 7, 7),
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// "This creature's controller and that player each draw half that many cards, rounded down."
/// ([CR 615.5](https://yawgatog.com/resources/magic-rules/#R6155)).
const BOTH_DRAW: &[Scenario] = &[
    Scenario::new("combat damage to a player is prevented and both players draw half as many")
        .interaction(&[names::CRAW_WURM])
        .battlefield(P0, &[SOKRATES, names::CRAW_WURM])
        .library(P0, &[ISLAND; 9])
        .library(P1, &[ISLAND; 9])
        .actions(&[
            ME.activates(SOKRATES, 1),
            ME.targets(names::CRAW_WURM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::CRAW_WURM),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.has_cards(Zone::Hand, 3),
            THEM.has_cards(Zone::Hand, 3),
        ]),
    // CR 615.12: "Those effects won’t prevent any damage, but any additional effects they have
    // will take place." Half of 3 is rounded down.
    Scenario::new("combat damage that can't be prevented is dealt, and both players draw")
        .interaction(&[BALOTH])
        .battlefield(P0, &[SOKRATES, BALOTH])
        .library(P0, &[ISLAND; 9])
        .library(P1, &[ISLAND; 9])
        .actions(&[
            ME.activates(SOKRATES, 1),
            ME.targets(BALOTH),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BALOTH),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(CADUCEUS, WHILE_LIFE_IS_HIGH), (SOKRATES, BOTH_DRAW)];
