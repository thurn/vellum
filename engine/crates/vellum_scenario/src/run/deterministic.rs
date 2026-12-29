//! A scenario's final public facts for comparisons that require a deterministic script.

use std::sync::Arc;

use vellum_engine::chance::Random;
use vellum_engine::event::{Event, Reason};
use vellum_engine::{CardTable, GameTable, Layout, Outcome, State, Step};

use super::Runner;
use super::snapshot::play_snapshot;
use crate::setup::{Slots, with_shared_layout};
use crate::{Assertion, Ending, Failure, Scenario};

/// Play the scenario and return its public facts, including who won if it ended.
/// Returns no facts if play used chance, even if the script then failed to replay.
pub fn outcome_if_deterministic(
    cards: &'static CardTable,
    scenario: &Scenario,
) -> Result<Option<Vec<Assertion>>, Failure> {
    with_shared_layout(cards, scenario, Slots::Dealt, scenario, play, play)
}

fn play<L: Layout>(
    table: Arc<GameTable>,
    state: State<L>,
    scenario: &Scenario,
) -> Result<Option<Vec<Assertion>>, Failure> {
    let initial_rng = state.rng();
    let mut runner = Runner::from_shared_position(table, state);
    let result = play_snapshot(&mut runner, scenario, false, |_, _, _| {});
    // Some shuffles, such as randomizing a face-down pile, emit no library event.
    if runner.s.rng() != initial_rng
        || runner.events.events().iter().any(|event| {
            matches!(
                event,
                Event::LibraryShuffled { .. }
                    | Event::ZoneChange {
                        reason: Reason::RandomDiscard,
                        ..
                    }
            )
        })
        || runner.events.chance.as_ref().is_some_and(|chance| {
            // Learning the identity of a card in a prearranged deck uses no randomness.
            chance
                .happened()
                .iter()
                .any(|event| !matches!(event, Random::Reveal { .. }))
        })
    {
        return Ok(None);
    }

    let mut facts = result?;
    let ending = match runner.position {
        Some(Step::Over(Outcome::Win(player))) => Ending::Win { player },
        Some(Step::Over(Outcome::Draw)) => Ending::Draw,
        Some(Step::Over(Outcome::Stalled(reason))) => {
            return Err(Failure {
                scenario: scenario.name,
                action: None,
                message: format!("game stalled: {reason:?}"),
            });
        }
        _ => Ending::InProgress,
    };
    facts.push(Assertion::Outcome { outcome: ending });
    Ok(Some(facts))
}
