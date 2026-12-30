//! Attacks and blocks that one player's cards settle for others: creatures that attack together or
//! not at all ([`vellum_card::Governed::AllAttackIfAnyMatchingDoes`]) and creatures that a triggered
//! ability has block one attacker ([`vellum_card::Governed::MustBlockBy`]) ([CR 508.1d],
//! [CR 509.1c]), creatures an opponent chooses to attack on their next turn while the others can't,
//! blocks "as though it had shadow" ([CR 702.28b]), and triggers that compare the powers of the
//! creatures of a block ([CR 509.3d]). And lands that make one color for a turn ([CR 614.1a]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//! [CR 702.28b]: https://yawgatog.com/resources/magic-rules/#R70228b

use vellum_card::Colors;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const WEB: &str = names::MAGNETIC_WEB;
const ORACLE: &str = names::ORACLE_EN_VEC;
const DRYAD: &str = names::HEARTWOOD_DRYAD;
const DIFFUSION: &str = names::WALL_OF_DIFFUSION;
const ARENA: &str = names::NO_QUARTER;
const HALL: &str = names::HALL_OF_GEMSTONE;
/// A 3/1 with shadow.
const MARAUDER: &str = names::DAUTHI_MARAUDER;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const OGRE: &str = names::GRAY_OGRE;
/// "{1}, {T}: Tap target artifact, creature, or land."
const ICY: &str = names::ICY_MANIPULATOR;
const BOLT: &str = names::LIGHTNING_BOLT;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;

const fn magnet(card: &'static str) -> Permanent {
    Permanent::new(card).counters(CounterKind::Magnet, 1)
}

const MAGNETS: &[Scenario] = &[
    Scenario::new("a creature with a magnet counter that attacks brings each other one along")
        .permanents(P0, &[Permanent::new(WEB), magnet(BEARS), magnet(OGRE)])
        .battlefield(P0, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The three creatures, and to attack with none.
            ME.deciding(DecisionKind::Attacker, 4),
            ME.attacks_with(BEARS),
            // The declaration can't end without the Ogre.
            ME.deciding(DecisionKind::Attacker, 2),
            ME.attacks_with(OGRE),
            ME.done_attacking(),
            Action::order_trigger(P0, WEB, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(OGRE, 1),
            ME.tapped(GIANT, 0),
            THEM.life(16),
        ]),
    Scenario::new("a creature with no magnet counter attacks alone")
        .permanents(P0, &[Permanent::new(WEB), magnet(BEARS), magnet(OGRE)])
        .battlefield(P0, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(BEARS, 0),
            THEM.life(17),
        ]),
    Scenario::new("a magnet attacker is blocked by the defending player's magnet creatures")
        .permanents(P0, &[Permanent::new(WEB), magnet(GIANT)])
        .permanents(P1, &[magnet(BEARS)])
        .battlefield(P1, &[OGRE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            // Done is withheld while the Bears could still block.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
];

/// The Oracle's player picks an opponent, who names the creatures that will attack.
const DRAWS: Scenario = Scenario::new("Oracle en-Vec")
    .interaction(&[ICY])
    .battlefield(P0, &[ORACLE, ICY, PLAINS])
    .library(P0, &[PLAINS; 4])
    .battlefield(P1, &[BEARS, GIANT])
    .library(P1, &[FOREST; 4]);

const CHOSEN_ATTACKERS: &[Scenario] = &[
    DRAWS
        .titled("the chosen creature attacks, the other can't, and neither is destroyed")
        .actions(&[
            ME.activates(ORACLE, 0),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.done_picking(),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(BEARS, 1),
            THEM.attacking(GIANT, 0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.life(18),
            THEM.controls(BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
    DRAWS
        .titled("a chosen creature that was tapped and didn't attack is destroyed")
        .actions(&[
            ME.activates(ORACLE, 0),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.done_picking(),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.activates(ICY, 0),
            // Neither player could do anything else, so it has resolved.
            ME.targets(BEARS),
            THEM.tapped(BEARS, 1),
            advance_to(2, TurnStep::End),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(GIANT, 1),
            ME.life(20),
        ]),
    DRAWS
        .titled("with no creature chosen, none can attack and none is destroyed")
        .actions(&[
            ME.activates(ORACLE, 0),
            Resolve,
            THEM.done_picking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.life(20),
            THEM.controls(BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
];

const SHADOWS: &[Scenario] =
    &[
        Scenario::new("a creature that blocks as though it had shadow blocks one with shadow")
            .battlefield(P0, &[MARAUDER])
            .battlefield(P1, &[DRYAD, BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MARAUDER),
                // Done and the Dryad.
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.chooses(DecisionKind::Blocker, DRYAD),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, MARAUDER, 1),
                THEM.has(Zone::Graveyard, DRYAD, 1),
                THEM.life(20),
            ]),
    ];

const WITHOUT_SHADOW: &[Scenario] =
    &[
        Scenario::new("a creature that blocks as though it had shadow blocks one without it too")
            .battlefield(P0, &[OGRE])
            .battlefield(P1, &[DIFFUSION])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(OGRE),
                THEM.chooses(DecisionKind::Blocker, DIFFUSION),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(DIFFUSION, 1),
                THEM.life(20),
            ]),
    ];

const COMPARED_POWERS: &[Scenario] = &[
    Scenario::new("a blocker with lesser power is destroyed before damage")
        .battlefield(P0, &[ARENA, GIANT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(GIANT, 1),
        ]),
    Scenario::new("an attacker with lesser power is destroyed by the block")
        .battlefield(P0, &[ARENA, BEARS])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
];

const ONE_COLOR: &[Scenario] =
    &[
        Scenario::new("a Forest makes the color that the player chose in their upkeep")
            .interaction(&[BOLT])
            .battlefield(P0, &[HALL])
            .library(P0, &[FOREST; 2])
            .battlefield(P1, &[FOREST])
            .hand(P1, &[BOLT])
            .library(P1, &[PLAINS; 2])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.chooses_color(Colors::RED),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WEB, MAGNETS),
    (ORACLE, CHOSEN_ATTACKERS),
    (DRYAD, SHADOWS),
    (DIFFUSION, WITHOUT_SHADOW),
    (ARENA, COMPARED_POWERS),
    (HALL, ONE_COLOR),
];
