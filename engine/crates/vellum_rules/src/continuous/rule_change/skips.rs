//! The steps and phases that a rule in force has a player skip.
//!
//! Implements: none. Asks the rule changes that the turn structure reads.

use vellum_card::Governed;

use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether the active player, or one of them where teams share their turns (see [CR 805.8]: "If an
/// effect causes a player to skip a step, phase, or turn, that player’s team does so."), skips a step ([`Governed::TakeStep`]), or any phase of a kind
/// ([`Governed::TakePhase`]), under a rule in force that `is_it` accepts
/// (see [CR 500.11]): "To skip a step, phase, or turn is to proceed past it as though
/// it didn’t exist."
///
/// The end of the step before can change what the layers read, as attacking creatures leave
/// combat (see [CR 511.3]: "all creatures, battles, and planeswalkers are removed from
/// combat"), so this refreshes them first. Without a card that skips a step, it reads nothing.
///
/// [`Full`] as [`layers::refresh`] gives it.
///
/// [CR 500.11]: https://yawgatog.com/resources/magic-rules/#R50011
/// [CR 511.3]: https://yawgatog.com/resources/magic-rules/#R5113
/// [CR 805.8]: https://yawgatog.com/resources/magic-rules/#R8058
pub(crate) fn skips<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    is_it: &dyn Fn(Governed) -> bool,
) -> Result<bool, Full> {
    let of_kind = t.rules_of(RuleKind::SkipStep);
    if of_kind.is_empty() {
        return Ok(false);
    }
    layers::refresh(s, t, sink)?;
    Ok(s.active_players().any(|player| {
        let rules = s.rules_for(player).common(of_kind);
        rules.iter().any(|id| is_it(t.rule(id).what))
    }))
}
