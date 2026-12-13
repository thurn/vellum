//! Spells that target a creature by its combat role: a blocked creature stays blocked when its
//! blockers leave combat ([CR 509.1h]), and only a creature declared as a blocker is a blocking
//! creature ([CR 509.1g]).
//!
//! [CR 509.1g]: https://yawgatog.com/resources/magic-rules/#R5091g
//! [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const GROUND: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;

/// Smite destroys an attacker whose only blocker Lightning Bolt destroyed: "A creature
/// remains blocked even if all the creatures blocking it are removed from combat."
pub const STILL_BLOCKED: &[Scenario] =
    &[
        Scenario::new("Smite destroys a blocked attacker after its only blocker died")
            .interaction(&[names::LIGHTNING_BOLT])
            .battlefield(P0, &[GROUND, names::MOUNTAIN])
            .hand(P0, &[names::LIGHTNING_BOLT])
            .battlefield(P1, &[BEARS, names::PLAINS])
            .hand(P1, &[names::SMITE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GROUND),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets(BEARS),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.passes(),
                // The attacker is the only blocked creature, so Smite targets it without asking.
                THEM.casts(names::SMITE),
                ME.has(Zone::Graveyard, GROUND, 1),
            ]),
    ];

/// Righteousness's "target blocking creature" offers the two blockers and not the creature
/// they block.
pub const BLOCKING_ONLY: &[Scenario] =
    &[
        Scenario::new("Righteousness targets only blocking creatures, not the attacker")
            .battlefield(P0, &[GROUND])
            .battlefield(P1, &[BEARS, WOLF, names::PLAINS, names::PLAINS])
            // The second copy keeps the defending player's priority in the declare blockers step, so
            // the scenario stops there while the bonus lasts.
            .hand(P1, &[names::RIGHTEOUSNESS, names::RIGHTEOUSNESS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GROUND),
                Action::choose(P1, DecisionKind::Blocker, BEARS),
                Action::choose(P1, DecisionKind::Blocker, WOLF),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.passes(),
                THEM.casts(names::RIGHTEOUSNESS),
                THEM.deciding(DecisionKind::Target, 2),
                THEM.targets(BEARS),
    Resolve,
                THEM.pt(BEARS, 9, 9),
            ]),
    ];
