//! Matches triggers that wait for a step or phase to begin.
//!
//! Implements: none. See CR 500.6 for when these abilities trigger.

use vellum_card::{Objects, Players, Trigger};
use vellum_kernel::listener::StepTrigger;

use super::subject::MatchSubject;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::TurnStep;

/// Whether a trigger waiting for the beginning of a step or phase waits for `step` (see [CR 500.6]):
/// "When a phase or step begins, any abilities that trigger 'at the beginning of' that phase or
/// step trigger."
///
/// [CR 500.6]: https://yawgatog.com/resources/magic-rules/#R5006
pub(in crate::stack) fn begins(
    event: StepTrigger,
    step: TurnStep,
    first: impl FnOnce() -> bool,
) -> bool {
    match event {
        StepTrigger::Step(at) => at == step,
        StepTrigger::FirstStep(at) => at == step && first(),
        // see CR 505.1: "There are two main phases in a turn."
        StepTrigger::MainPhase => {
            matches!(step, TurnStep::PrecombatMain | TurnStep::PostcombatMain)
        }
    }
}

/// Whether `trigger` waits for a step of the player who controls what its source is attached to: "At
/// the beginning of the upkeep of enchanted creature's controller".
#[inline]
pub(super) fn is_of_hosts_controller(trigger: &Trigger) -> bool {
    matches!(trigger.whose, Players::ControllerOf(Objects::AttachedTo))
}

/// Whether `active` controls, as the step begins, the permanent the ability's source is attached
/// to. The controller of the Aura may be another player (see [CR 303.4e]): "An Aura's controller is
/// separate from the enchanted object's controller or the enchanted player; the two need not be the
/// same." An Aura attached to a player or to nothing has no such permanent.
///
/// [CR 303.4e]: https://yawgatog.com/resources/magic-rules/#R3034e
#[cold]
#[inline(never)]
pub(super) fn controls_host<L: Layout>(subject: &MatchSubject<'_, L>, active: Seat) -> bool {
    (subject.attached_host()).is_some_and(|host| subject.state.controller(host) == active)
}

/// Whether `trigger` waits for a step of the player its source permanent chose as it entered:
/// "At the beginning of the chosen player's upkeep".
#[inline]
pub(super) fn is_of_chosen(trigger: &Trigger) -> bool {
    matches!(trigger.whose, Players::Chosen)
}

/// Whether `active` is the player the ability's source permanent remembers choosing. The choice
/// stays with the permanent even if it changes controllers, and a player who has left the game
/// takes no further steps (see [CR 603.2]).
///
/// [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032
#[cold]
#[inline(never)]
pub(super) fn is_chosen_player<L: Layout>(subject: &MatchSubject<'_, L>, active: Seat) -> bool {
    subject
        .source
        .and_then(|slot| subject.state.chosen_player(slot))
        == Some(active)
}
