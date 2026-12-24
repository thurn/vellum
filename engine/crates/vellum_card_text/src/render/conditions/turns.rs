//! Wordings about turns, and how a comparison reads the other way round.

use crate::Comparison;

/// "The first combat phase of the turn", "the first end step of the turn".
pub(super) fn first_of_turn(step: crate::TurnStep) -> String {
    let what = if step == crate::TurnStep::BeginningOfCombat {
        "combat phase"
    } else {
        crate::render::words::step_noun(step)
    };
    format!("the first {what} of the turn")
}

pub(super) const fn invert_comparison(comparison: Comparison) -> Option<Comparison> {
    Some(match comparison {
        Comparison::AtLeast => Comparison::LessThan,
        Comparison::MoreThan => Comparison::AtMost,
        Comparison::AtMost => Comparison::MoreThan,
        Comparison::LessThan => Comparison::AtLeast,
        Comparison::Equal | Comparison::Prime => return None,
    })
}
