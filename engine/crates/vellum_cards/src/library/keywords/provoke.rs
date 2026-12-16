//! Provoke ([CR 702.39](https://yawgatog.com/resources/magic-rules/#R70239)), on Goblin
//! Grappler, a 1/1 with provoke, and the requirement it makes, that its target blocks it this
//! combat if able ([CR 509.1c](https://yawgatog.com/resources/magic-rules/#R5091c)).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

/// A 1/1 with provoke.
pub const GRAPPLER: &str = names::GOBLIN_GRAPPLER;
/// A 2/2 to provoke.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 3/1 flier that can block only creatures with flying.
const BORROWER: &str = names::BRAZEN_BORROWER;

/// Goblin Grappler provokes tapped Grizzly Bears: they untap, and the defending player may
/// not leave them out of the declaration of blockers, so they block it and the Grappler dies.
/// A requirement that can't be obeyed asks nothing: Brazen Borrower can block only creatures
/// with flying, so provoked it blocks nothing. Two provokes of one creature are obeyed as often
/// as possible, once, by blocking either Grappler (CR 509.1c).
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Goblin Grappler provokes a tapped creature, which untaps and must block it")
        .battlefield(P0, &[GRAPPLER])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GRAPPLER),
            // The Bears are the one creature it may target.
            Resolve,
            ME.yes(),
            THEM.tapped(BEARS, 0),
            // Blocking with the Bears is the one legal declaration, so the defending player is
            // not asked: an unscripted declaration would fail the scenario.
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Graveyard, GRAPPLER, 1),
            THEM.has(Zone::Battlefield, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("A provoked creature that can't block the Grappler doesn't block")
        .battlefield(P0, &[GRAPPLER])
        .battlefield(P1, &[BORROWER])
        .interaction(&[BORROWER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GRAPPLER),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Battlefield, GRAPPLER, 1),
            THEM.life(19),
        ]),
    Scenario::new("A creature provoked twice blocks one of the two Grapplers")
        .battlefield(P0, &[GRAPPLER, GRAPPLER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GRAPPLER),
            ME.attacks_with(GRAPPLER),
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            // The Bears must block, so they are declared without asking (no Done is offered),
            // and the defending player picks which Grappler they block.
            THEM.deciding(DecisionKind::BlockTarget, 2),
            THEM.chooses(DecisionKind::BlockTarget, GRAPPLER),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Graveyard, GRAPPLER, 1),
            THEM.life(19),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GRAPPLER, SCENARIOS)];
