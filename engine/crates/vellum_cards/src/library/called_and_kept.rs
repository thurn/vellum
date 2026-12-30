//! A creature that brings every other one along as it attacks ([CR 508.1d]), one that a chosen player
//! may target as though it didn't have shroud ([CR 609.4]), damage to a creature that is dealt to its
//! controller ([CR 614.9]), and artifacts that nobody can enchant and no other player can gain control
//! of while a creature is untapped ([CR 101.2]).
//!
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const BEY: &str = names::VIASHINO_BEY;
const WILLOW: &str = names::AUTUMN_WILLOW;
const LINK: &str = names::TREACHEROUS_LINK;
const GUARDIAN: &str = names::GUARDIAN_BEAST;
const STEAL: &str = names::STEAL_ARTIFACT;
const ICY: &str = names::ICY_MANIPULATOR;
const MANALITH: &str = names::MANALITH;
const SHATTER: &str = names::SHATTER;
const SHOCK: &str = names::SHOCK;
const BEARS: &str = props::GREEN_CREATURE.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

const BRINGS_THE_OTHERS: &[Scenario] = &[
    Scenario::new("a creature attacks alone though Viashino Bey stays home")
        .battlefield(P0, &[BEY, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(BEY, 0),
            THEM.life(18),
        ]),
    Scenario::new("every creature attacks once Viashino Bey does")
        .battlefield(P0, &[BEY, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The other creature has to follow, so nothing is asked about it.
            ME.attacks_with(BEY),
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(BEARS, 1),
            THEM.life(14),
        ]),
];

const OPEN_TO_ONE_PLAYER: &[Scenario] =
    &[
        Scenario::new("only the player chosen can target Autumn Willow")
            .interaction(&[SHOCK])
            .hand(P0, &[SHOCK])
            .hand(P1, &[SHOCK])
            .battlefield(P0, &[WILLOW, FOREST, MOUNTAIN])
            .battlefield(P1, &[MOUNTAIN])
            .actions(&[
                ME.activates(WILLOW, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(SHOCK),
                // The two players.
                ME.deciding(DecisionKind::Target, 2),
                ME.targets_player(THEM),
                THEM.casts(SHOCK),
                // Autumn Willow too.
                THEM.deciding(DecisionKind::Target, 3),
                THEM.targets(WILLOW),
                // Both spells.
                Resolve,
                THEM.life(18),
                ME.has(Zone::Battlefield, WILLOW, 1),
            ]),
    ];

const DEALT_TO_ITS_CONTROLLER: &[Scenario] =
    &[
        Scenario::new("damage to a creature with Treacherous Link is dealt to its controller")
            .interaction(&[SHOCK])
            .hand(P0, &[LINK, SHOCK])
            .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN])
            .battlefield(P1, &[BEARS])
            .actions(&[
                // The one creature is the target.
                ME.casts(LINK),
                Resolve,
                ME.casts(SHOCK),
                ME.targets(BEARS),
                Resolve,
                THEM.life(18),
                THEM.has(Zone::Battlefield, BEARS, 1),
            ]),
    ];

const KEPT_WHILE_UNTAPPED: &[Scenario] = &[
    Scenario::new("an Aura can't target the artifacts of an untapped Guardian Beast's controller")
        .interaction(&[STEAL, ICY, MANALITH])
        .hand(P0, &[STEAL])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ICY])
        .battlefield(P1, &[GUARDIAN, MANALITH])
        .actions(&[
            // The caster's own artifact is the one target.
            ME.casts(STEAL),
            Resolve,
            ME.controls(ICY, 1),
            THEM.controls(MANALITH, 1),
        ]),
    Scenario::new("Shatter can't destroy an artifact while Guardian Beast is untapped")
        .interaction(&[SHATTER, MANALITH])
        .hand(P0, &[SHATTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GUARDIAN, MANALITH])
        .actions(&[
            // The one artifact is the target.
            ME.casts(SHATTER),
            Resolve,
            THEM.controls(MANALITH, 1),
        ]),
    Scenario::new("an artifact can be stolen once Guardian Beast is tapped")
        .interaction(&[STEAL, ICY, MANALITH])
        .hand(P0, &[STEAL])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ICY])
        .battlefield(P1, &[GUARDIAN, MANALITH])
        .actions(&[
            ME.activates(ICY, 0),
            ME.targets(GUARDIAN),
            Resolve,
            ME.casts(STEAL),
            ME.targets(MANALITH),
            Resolve,
            ME.controls(MANALITH, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BEY, BRINGS_THE_OTHERS),
    (WILLOW, OPEN_TO_ONE_PLAYER),
    (LINK, DEALT_TO_ITS_CONTROLLER),
    (GUARDIAN, KEPT_WHILE_UNTAPPED),
];
