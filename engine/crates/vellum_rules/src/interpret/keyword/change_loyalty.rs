//! Changing loyalty counters on the resolving ability's source as an effect
//! ([`vellum_card::KeywordEffect::ChangeLoyalty`]).
//!
//! Implements: none. Counter additions and removals belong to [`crate::zones::counters`].

use vellum_card::CounterKind;
use vellum_kernel::UnsignedNumber as _;

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::zones::counters;

/// [`KeywordEffect::ChangeLoyalty`](vellum_card::KeywordEffect::ChangeLoyalty): applies a signed
/// loyalty counter change to the resolving source on the battlefield (see [CR 606.4],
/// see [CR 609.3]). Positive changes put counters as an effect; negative changes remove as many
/// loyalty counters as the permanent has and count as done only when the full removal happened.
///
/// [CR 606.4]: https://yawgatog.com/resources/magic-rules/#R6064
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    delta: i8,
) -> Result<Outcome<L>, Full> {
    if delta == 0 {
        return Ok(Outcome::NOTHING);
    }
    let Some(source) = run
        .resolution()
        .source()
        .and_then(|source| run.state().permanent(source))
    else {
        return Ok(Outcome::NOTHING);
    };
    let slot = source.slot();
    let wanted = L::Count::from(delta.unsigned_abs());
    let before = run.state().counters_of(slot, CounterKind::Loyalty);
    if delta > 0 {
        let by = counters::Putter::effect(run.you());
        counters::add(run.game(), source, CounterKind::Loyalty, wanted, by)?;
        let after = run.state().counters_of(slot, CounterKind::Loyalty);
        let added = after.to_u64().saturating_sub(before.to_u64());
        if added == 0 {
            return Ok(Outcome::NOTHING);
        }
        let added = u32::try_from(added).unwrap_or(u32::MAX);
        return Outcome::of(Bitboard::single(slot), added);
    }
    if before.to_u64() == 0 {
        return Ok(Outcome::NOTHING);
    }
    let by = Some(run.you());
    counters::remove(run.game(), source, CounterKind::Loyalty, wanted, by)?;
    let after = run.state().counters_of(slot, CounterKind::Loyalty);
    let removed = before.to_u64().saturating_sub(after.to_u64());
    if removed < u64::from(delta.unsigned_abs()) {
        return Ok(Outcome::NOTHING);
    }
    let removed = u32::try_from(removed).unwrap_or(u32::MAX);
    Outcome::of(Bitboard::single(slot), removed)
}
