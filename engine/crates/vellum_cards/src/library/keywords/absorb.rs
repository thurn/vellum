//! Absorb ([CR 702.64](https://yawgatog.com/resources/magic-rules/#R70264)), which Lymph Sliver, a
//! 3/3, gives to every Sliver creature.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, THEM, advance_to};

use crate::{names, props};

/// "All Sliver creatures have absorb 1."
const LYMPH: &str = names::LYMPH_SLIVER;
/// A 2/2 creature that is no Sliver.
const BEARS: &str = props::GREEN_CREATURE.card;

/// Absorb prevents 1 of the damage from each source, so two 2/2 blockers deal a 3/3 Sliver 2
/// damage in all and it survives, where preventing 1 from the two together would leave the 3 that
/// destroy it ([CR 702.64b]): "Each absorb ability can prevent only N damage from any one source at
/// any one time. It will apply separately to damage from other sources, or to damage dealt by the
/// same source at a different time." Two instances each prevent 1 ([CR 702.64c]): "If an object has
/// multiple instances of absorb, each applies separately." So a 4/4 deals a 3/3 Sliver with two of
/// them 2. The opponent's Slivers have absorb too, and a creature that is no Sliver does not.
///
/// [CR 702.64b]: https://yawgatog.com/resources/magic-rules/#R70264b
/// [CR 702.64c]: https://yawgatog.com/resources/magic-rules/#R70264c
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Absorb prevents 1 damage from each of two blockers")
        .battlefield(P0, &[LYMPH])
        .battlefield(P1, &[BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LYMPH),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(LYMPH, 1),
        ]),
    Scenario::new("Two instances of absorb each prevent 1 damage from one blocker")
        .battlefield(P0, &[LYMPH, LYMPH])
        .battlefield(P1, &[names::AIR_ELEMENTAL])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LYMPH),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, names::AIR_ELEMENTAL),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(LYMPH, 2),
        ]),
    Scenario::new("An opponent's Sliver absorbs damage and a creature that is no Sliver does not")
        .battlefield(P0, &[LYMPH, BEARS])
        .battlefield(P1, &[names::MUSCLE_SLIVER])
        .interaction(&[names::MUSCLE_SLIVER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // Muscle Sliver's own +1/+1 makes it a 2/2, which 2 damage would destroy.
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, names::MUSCLE_SLIVER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(names::MUSCLE_SLIVER, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(LYMPH, SCENARIOS)];
