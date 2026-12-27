//! How much damage is left once an ability has prevented some of what each source deals.
//!
//! Implements: none. The damage module applies the prevention effects.

use vellum_kernel::{Number, UnsignedNumber as _};

use crate::fixed::Full;
use crate::layout::Layout;

/// What is left of `amount` damage that `sources` tokens of a stack, or 1 source, deal together, once
/// `n` of what each of them deals is prevented.
pub(super) fn less_each<L: Layout>(
    amount: L::Count,
    n: u32,
    sources: u64,
) -> Result<L::Count, Full> {
    let prevented = u64::from(n).saturating_mul(sources);
    <L::Count as Number>::try_from_u64(amount.to_u64().saturating_sub(prevented))
        .ok_or_else(Full::here)
}

/// What is left of `amount` damage that `sources` tokens of a stack, or 1 source, deal together, once
/// half of what each of them deals, rounded up, is prevented.
pub(super) fn half<L: Layout>(amount: L::Count, sources: u64) -> Result<L::Count, Full> {
    let amount = amount.to_u64();
    let each = amount / sources.max(1);
    let prevented = each.div_ceil(2).saturating_mul(sources.max(1));
    <L::Count as Number>::try_from_u64(amount.saturating_sub(prevented)).ok_or_else(Full::here)
}

/// What is left of `amount` damage that `sources` tokens of a stack, or 1 source, deal together, once
/// all but `n` of what each of them deals is prevented.
pub(super) fn all_but<L: Layout>(amount: L::Count, n: u8, sources: u64) -> Result<L::Count, Full> {
    let kept = u64::from(n).saturating_mul(sources);
    <L::Count as Number>::try_from_u64(amount.to_u64().min(kept)).ok_or_else(Full::here)
}
