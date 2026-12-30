//! Attacking as though hasty ([`vellum_card::Governed::AttackAsThoughHasty`]), the creatures that
//! attack one defender together ([`vellum_card::Filter::AttackingSameAs`]) and the shelter from
//! all but flyers and islandwalkers that a skipped draw gives.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const SADDLEBRUTE: &str = names::FRENZIED_SADDLEBRUTE;
const ENERGY: &str = names::INSTILL_ENERGY;
const SANCTUARY: &str = names::ISLAND_SANCTUARY;
const SKIRMISHER: &str = names::KITESAIL_SKIRMISHER;
const ANGEL: &str = names::SERRA_ANGEL;
const WALKER: &str = props::PLANESWALKER.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const FOREST: &str = names::FOREST;

const ENERGIZED: &[Scenario] =
    &[
        Scenario::new("a creature cast this turn attacks with the Aura on it")
            .battlefield(P0, &[FOREST; 3])
            .battlefield(P1, &[ELK])
            .hand(P0, &[BEARS, ENERGY])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                ME.casts(ENERGY),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                // The Aura's controller may untap before blocks.
                ME.passes(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];

const BRUTE: &[Scenario] = &[
    Scenario::new("a creature cast this turn attacks the Brute controller's opponent")
        .battlefield(P0, &[SADDLEBRUTE, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("an opponent's Brute gives no sick creature an attack on its controller")
        .battlefield(P0, &[ELK, FOREST, FOREST])
        .battlefield(P1, &[SADDLEBRUTE])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The creature that was there already, or nothing.
            ME.deciding(DecisionKind::Attacker, 2),
            ME.done_attacking(),
        ]),
    Scenario::new("with three players a sick creature attacks past the Brute's controller")
        .seats(3)
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SADDLEBRUTE])
        .hand(P0, &[BEARS])
        .library(P2, &[FOREST; 3])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
];

const SHELTER: &[Scenario] = &[
    Scenario::new("after a skipped draw only the flyer can attack")
        .battlefield(P0, &[SANCTUARY])
        .battlefield(P1, &[BEARS, ANGEL])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .actions(&[
            // The turn before the shelter, when both may attack.
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            ME.passes(),
            ME.yes(),
            ME.has(Zone::Hand, FOREST, 0),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(ANGEL),
            advance_to(4, TurnStep::PostcombatMain),
            ME.life(16),
        ]),
];

const ABOARD: &[Scenario] =
    &[
        Scenario::new("only a creature attacking the same player is offered flying")
            .battlefield(P0, &[SKIRMISHER, BEARS, ELK, WOLF])
            .permanents(
                P1,
                &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 3)],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SKIRMISHER),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.attacks_with(BEARS),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.attacks_with(ELK),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.attacks_with(WOLF),
                ME.chooses(DecisionKind::AttackTarget, WALKER),
                // Bears and Elk, not the Wolf that attacks the planeswalker.
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(BEARS),
                Resolve,
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ENERGY, ENERGIZED),
    (SADDLEBRUTE, BRUTE),
    (SANCTUARY, SHELTER),
    (SKIRMISHER, ABOARD),
];
