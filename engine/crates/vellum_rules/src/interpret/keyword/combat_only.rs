//! "Only the chosen creatures can attack during that combat phase"
//! ([`vellum_card::KeywordEffect::CombatOnly`]), of a combat phase that the instruction before
//! added.
//!
//! Implements: none. Starts resolved rule changes for their stated duration (see CR 611.2a).

use vellum_card::{ONLY_CHOSEN_ATTACK, Objects};
use vellum_kernel::Number as _;

use crate::continuous::start;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration, Subject};

/// Keeps every creature from attacking in the added phase but those `objects` names now (see
/// CR 508.1c). The ban is a rule of that phase, and each creature it spares keeps the number of the
/// phase's first step, so a second effect that adds another combat spares its own creatures alone.
/// The outcome is that of the instruction before.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let before = run.outcome();
    let added = u32::try_from(before.number.to_i64()).unwrap_or_default();
    let Some(step) = run.state().first_step_of_added_combat(added) else {
        return Ok(before);
    };
    let you = run.resolution().entry.controller();
    let rule = (run.game().table.rule_id(&ONLY_CHOSEN_ATTACK))
        .expect("a rule change that this instruction starts");
    let mut chosen = run.permanents(objects);
    let (game, resolution) = run.resolving();
    let ban = Continuous::InPhase(you, rule, step);
    start(game, resolution, ban, Duration::EndOfTurn)?;
    while let Some(permanent) = run.state().next_permanent(&mut chosen) {
        let (game, resolution) = run.resolving();
        let spares = Continuous::RuleBy(Subject::Object(permanent.into()), rule, step);
        start(game, resolution, spares, Duration::EndOfTurn)?;
    }
    Ok(before)
}
