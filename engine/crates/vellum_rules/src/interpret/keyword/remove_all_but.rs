//! Remove all but some counters of a kind from the source (see [CR 122.1]).
//!
//! [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221

use vellum_card::Objects;
use vellum_kernel::Number as _;

use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::CounterKind;
use crate::zones::counters;

/// [`KeywordEffect::RemoveAllBut`](vellum_card::KeywordEffect::RemoveAllBut): "Remove all but
/// `keep` `kind` counters from this source." (see [CR 122.1]) \"A counter is a marker placed on an
/// object or player that modifies its characteristics and/or interacts with a rule, ability, or
/// effect.\" The source loses every counter of the kind beyond `keep`, and none when it has `keep`
/// or fewer. A source that has left the battlefield has nothing to remove. The outcome is the
/// counters actually removed, which a later \"that many\" reads (see CR 609.3: \"the player does
/// as much as possible\").
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    kind: CounterKind,
    keep: u8,
) -> Result<Outcome<L>, Stop> {
    let permanents = run.permanents(Objects::This);
    let mut removed = 0_u64;
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        let slot = object.slot();
        let before = run.state().counters_of(slot, kind).to_i64().unsigned_abs();
        let extra = before.saturating_sub(u64::from(keep));
        if extra == 0 {
            continue;
        }
        let by = Some(run.you());
        counters::remove(
            run.game(),
            object,
            kind,
            L::Count::try_from_u64(extra).ok_or(Full::here())?,
            by,
        )?;
        let after = run.state().counters_of(slot, kind).to_i64().unsigned_abs();
        removed += before.saturating_sub(after);
    }
    Ok(Outcome::of_count(
        permanents.slots(),
        L::Count::try_from_u64(removed).ok_or(Full::here())?,
    ))
}
