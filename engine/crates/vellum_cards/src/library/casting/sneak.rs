//! Rules-library scenarios for sneak (CR 702.190a): a spell cast for its sneak cost in its
//! caster's declare blockers step, returning an unblocked attacker to its owner's hand.

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to};

use crate::names;

const TECHNIQUE: &str = names::DONATELLOS_TECHNIQUE;
const BEARS: &str = names::GRIZZLY_BEARS;

/// Donatello's Technique, a sorcery, is cast for {U} at instant speed in its caster's declare
/// blockers step, returning the unblocked Grizzly Bears, and draws two cards. In the main
/// phase before, with one Island, it can't be cast at all: its sneak cost isn't offered there.
pub const SNEAK: &[Scenario] = &[Scenario::new(
    "Donatello's Technique is cast for its sneak cost returning an unblocked attacker",
)
.hand(P0, &[TECHNIQUE])
.battlefield(P0, &[names::ISLAND, BEARS])
.library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
.actions(&[
    ME.deciding(DecisionKind::Priority, 1), // Only pass: no sneak in a main phase.
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    advance_to(1, TurnStep::DeclareBlockers),
    Action::Cast {
        player: P0,
        card: TECHNIQUE,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    },
    ME.has(Zone::Hand, BEARS, 1),
    Resolve,
    ME.has(Zone::Graveyard, TECHNIQUE, 1),
    ME.has_cards(Zone::Hand, 3),
])];
