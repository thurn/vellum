//! Where a generated run may leave out an action: a target the runner chose without asking,
//! and a cast that another answer to an earlier question takes away.

use vellum_engine::{Decision, DecisionKind, Step};
use vellum_scenario::{Action, Live};

use super::{Walk, act};

/// Plays `prelude` on `live` and returns the actions it ran.
pub(super) fn prelude(live: &mut Live, prelude: &[Action]) -> Result<Vec<Action>, String> {
    let mut ran = Vec::with_capacity(prelude.len());
    for &action in prelude {
        if chosen_silently(live, action) {
            continue;
        }
        live.act(action)
            .map_err(|e| format!("the witness's prelude: {e}"))?;
        ran.push(action);
    }
    Ok(ran)
}

/// Whether `action` names a target the runner already chose: the only legal one, so that a
/// player now has priority in its place, as an opponent holding an instant does.
fn chosen_silently(live: &mut Live, action: Action) -> bool {
    matches!(
        action,
        Action::Answer {
            kind: DecisionKind::Target,
            ..
        }
    ) && matches!(
        live.position(action),
        Ok(Step::Decide(d)) if d.kind == DecisionKind::Priority
    )
}

/// Takes `action` in `walk`, saying whether the walk ends there. A run that answers an
/// earlier question another way (`retried`) may no longer be offered the cast its opening
/// found: it is left out as unavailable, as a recipe's optional action is.
pub(super) fn act_in_run(walk: &mut Walk, action: Action, retried: bool) -> Result<bool, String> {
    match act(&mut walk.live, &mut walk.run.actions, action) {
        Err(_) if retried && matches!(action, Action::Cast { .. }) => {
            walk.run.unavailable = true;
            Ok(true)
        }
        ended => ended,
    }
}

/// A target or a chosen object among candidates that all have one name, as a creature and the
/// token that copies it do: no script can say which is meant, so the run goes on with one and is left out.
pub(super) fn one_of_alike(walk: &mut Walk, d: &Decision) -> Option<Action> {
    let mut names = (0..d.len())
        .map(vellum_engine::Choice::at)
        .map(|c| walk.live.name_of(d, c));
    let first = names.next().flatten()?;
    if !names.all(|name| name == Some(first)) {
        return None;
    }
    walk.run.unavailable = true;
    walk.live.picks(d).first().map(|&(_, action)| action)
}
