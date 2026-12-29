//! Scenarios for paradigm ([CR 702.192a], [CR 603.7a], [CR 603.7b], [CR 707.12]): exiling every
//! resolving paradigm spell, installing one recurring delayed trigger per controller and spell name
//! on first resolution, declining without losing future triggers, ignoring later resolutions of the
//! same name, tracking players separately, ignoring countered spells, and retaining the trigger if
//! the exiled card leaves exile.
//!
//! [CR 603.7a]: https://yawgatog.com/resources/magic-rules/#R6037a
//! [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
//! [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a
//! [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to};

use crate::names;

const DISSERTATION: &str = names::DECORUM_DISSERTATION;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const PULL: &str = names::PULL_FROM_ETERNITY;

/// First resolution installs one recurring delayed trigger; declining leaves next turn's trigger
/// intact; postcombat main phase does not trigger.
const DECLINE_THEN_CAST: &[Scenario] = &[Scenario::new(
    "paradigm declines on next first main, skips postcombat main, and casts copy the turn after",
)
.battlefield(P0, &[names::SWAMP; 5])
.hand(P0, &[DISSERTATION])
.library(P0, &[names::SWAMP; 8])
.library(P1, &[names::ISLAND; 8])
.actions(&[
    ME.casts(DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(18),
    ME.has(Zone::Exile, DISSERTATION, 1),
    // Postcombat main phase of turn 1 must not trigger paradigm.
    advance_to(1, TurnStep::PostcombatMain),
    THEM.life(18),
    // Turn 3 (P0's next turn): first main triggers; decline.
    advance_to(3, TurnStep::PrecombatMain),
    Resolve,
    ME.answers(DecisionKind::CastOffer, Pick::Pass),
    THEM.life(18),
    // Turn 5 (P0's following turn): trigger fires again; cast copy targeting P1.
    advance_to(5, TurnStep::PrecombatMain),
    Resolve,
    ME.chooses(DecisionKind::CastOffer, DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(16),
    ME.has(Zone::Exile, DISSERTATION, 1),
])];

/// A second resolution of the same spell name still exiles the spell, but installs no second
/// delayed trigger (only one `CastOffer` on the next first main phase).
const SECOND_COPY_EXILES_WITHOUT_SECOND_TRIGGER: &[Scenario] = &[Scenario::new(
    "second resolution of a paradigm spell exiles itself without installing a second trigger",
)
.battlefield(P0, &[names::SWAMP; 10])
.hand(P0, &[DISSERTATION, DISSERTATION])
.library(P0, &[names::SWAMP; 10])
.library(P1, &[names::ISLAND; 10])
.actions(&[
    ME.casts(DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    ME.casts(DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(16),
    ME.has(Zone::Exile, DISSERTATION, 2),
    ME.has(Zone::Graveyard, DISSERTATION, 0),
    // Only one trigger fires on turn 3; after declining it, advancing to postcombat main needs
    // no second decision.
    advance_to(3, TurnStep::PrecombatMain),
    Resolve,
    ME.answers(DecisionKind::CastOffer, Pick::Pass),
    advance_to(3, TurnStep::PostcombatMain),
    THEM.life(16),
])];

/// Each player's first resolution is tracked independently: P1 resolving the same spell installs
/// P1's own trigger on P1's first main phases without affecting P0.
const SECOND_PLAYER_TRACKED_SEPARATELY: &[Scenario] = &[Scenario::new(
    "second player resolving the same paradigm spell gets their own first-main trigger",
)
.battlefield(P0, &[names::SWAMP; 5])
.battlefield(P1, &[names::SWAMP; 5])
.hand(P0, &[DISSERTATION])
.hand(P1, &[DISSERTATION])
.library(P0, &[names::SWAMP; 10])
.library(P1, &[names::SWAMP; 10])
.actions(&[
    ME.casts(DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(18),
    advance_to(2, TurnStep::PrecombatMain),
    THEM.casts(DISSERTATION),
    THEM.targets_player(ME),
    Resolve,
    ME.life(18),
    THEM.has(Zone::Exile, DISSERTATION, 1),
    // Turn 3: P0's trigger fires, P1's does not.
    advance_to(3, TurnStep::PrecombatMain),
    Resolve,
    ME.chooses(DecisionKind::CastOffer, DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(16),
    // Turn 4: P1's trigger fires, P0's does not.
    advance_to(4, TurnStep::PrecombatMain),
    Resolve,
    THEM.chooses(DecisionKind::CastOffer, DISSERTATION),
    THEM.targets_player(ME),
    Resolve,
    ME.life(16),
])];

/// A countered paradigm spell does not exile itself, installs no trigger, and does not consume
/// its controller's first resolution.
const COUNTERED_DOES_NOT_COUNT: &[Scenario] = &[Scenario::new(
    "countered paradigm spell goes to graveyard and does not consume first resolution",
)
.battlefield(P0, &[names::SWAMP; 10])
.battlefield(P1, &[names::ISLAND; 2])
.hand(P0, &[DISSERTATION, DISSERTATION])
.hand(P1, &[COUNTERSPELL])
.library(P0, &[names::SWAMP; 10])
.library(P1, &[names::ISLAND; 10])
.actions(&[
    ME.casts(DISSERTATION),
    ME.targets_player(THEM),
    THEM.casts(COUNTERSPELL),
    ME.has(Zone::Graveyard, DISSERTATION, 1),
    ME.has(Zone::Exile, DISSERTATION, 0),
    // Second copy resolves and counts as P0's first resolution.
    ME.casts(DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(18),
    ME.has(Zone::Exile, DISSERTATION, 1),
    advance_to(3, TurnStep::PrecombatMain),
    Resolve,
    ME.chooses(DecisionKind::CastOffer, DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(16),
])];

/// Removing the exiled card from exile does not stop the recurring delayed trigger from creating
/// and offering a copy on future first main phases.
const RETAINED_WHEN_EXILED_CARD_LEAVES: &[Scenario] = &[Scenario::new(
    "paradigm delayed trigger still offers a copy after the exiled card leaves exile",
)
.interaction(&[PULL])
.battlefield(
    P0,
    &[
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::PLAINS,
    ],
)
.hand(P0, &[DISSERTATION, PULL])
.library(P0, &[names::SWAMP; 8])
.library(P1, &[names::ISLAND; 8])
.actions(&[
    ME.casts(DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(18),
    ME.has(Zone::Exile, DISSERTATION, 1),
    ME.casts(PULL),
    Resolve,
    ME.has(Zone::Exile, DISSERTATION, 0),
    ME.has(Zone::Graveyard, DISSERTATION, 1),
    advance_to(3, TurnStep::PrecombatMain),
    Resolve,
    ME.chooses(DecisionKind::CastOffer, DISSERTATION),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(16),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DISSERTATION, DECLINE_THEN_CAST),
    (DISSERTATION, SECOND_COPY_EXILES_WITHOUT_SECOND_TRIGGER),
    (DISSERTATION, SECOND_PLAYER_TRACKED_SEPARATELY),
    (DISSERTATION, COUNTERED_DOES_NOT_COUNT),
    (DISSERTATION, RETAINED_WHEN_EXILED_CARD_LEAVES),
];
