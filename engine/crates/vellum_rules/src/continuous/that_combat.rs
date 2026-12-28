//! Starts a rule change on the creatures an instruction before named, for a combat phase that an
//! instruction of the same ability added ([`vellum_card::Duration::ThatCombat`]): "Each of those
//! creatures attacks that combat if able. They can't attack you or planeswalkers you control that
//! combat."
//!
//! Implements: none. Starts resolved rule changes for their stated duration (see CR 611.2a).

use vellum_card::RuleChange;
use vellum_kernel::Number as _;
use vellum_kernel::effects::added_combat;

use super::start;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration, Subject};

/// Starts `rule` on each creature it names, to apply once the added combat phase begins. The
/// creatures are those it names now, "those creatures", so one that arrives later is not among them.
/// The outcome keeps how many phases were added, so that a
/// second rule change after this one finds the same phase. If none was, there is no such combat,
/// and nothing starts.
#[cold]
#[inline(never)]
pub(super) fn started<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
) -> Result<Outcome<L>, Full> {
    let before = run.outcome();
    let added = u32::try_from(before.number.to_i64()).unwrap_or_default();
    let Some(step) = run.state().first_step_of_added_combat(added) else {
        return Ok(before);
    };
    let Some(objects) = rule.what.about() else {
        return Ok(before);
    };
    let you = run.resolution().entry.controller();
    let number = added_combat::number(step, you).ok_or(Full::here())?;
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let mut permanents = run.permanents(objects);
    let mut about = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut permanents) {
        about.insert(permanent.slot());
        let change = Continuous::RuleBy(Subject::Object(permanent.into()), id, number);
        let (game, resolution) = run.resolving();
        start(game, resolution, change, Duration::AddedCombat)?;
    }
    Ok(Outcome::of_count(about, before.number))
}
