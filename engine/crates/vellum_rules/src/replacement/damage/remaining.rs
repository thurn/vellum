//! How much damage is left once an ability has prevented or taken off some of what each source
//! deals.
//!
//! Implements: none. The damage module applies the effects.

use vellum_kernel::{Number, UnsignedNumber as _};

use crate::fixed::Full;
use crate::layout::Layout;

/// What is left of `amount` damage that `sources` tokens of a stack, or 1 source, deal together, once
/// `n` of what each of them deals is prevented or taken off.
pub(super) fn less_each<L: Layout>(
    amount: L::Count,
    n: u32,
    sources: u64,
) -> Result<L::Count, Full> {
    let prevented = u64::from(n).saturating_mul(sources);
    <L::Count as Number>::try_from_u64(amount.to_u64().saturating_sub(prevented))
        .ok_or_else(Full::here)
}

/// `n` damage for each of the `sources` tokens of a stack, or 1 source, that still deal some of
/// `amount` together.
pub(super) fn of_each<L: Layout>(amount: L::Count, n: u64, sources: u64) -> Result<L::Count, Full> {
    (n.checked_mul(sources.min(amount.to_u64())))
        .and_then(<L::Count as Number>::try_from_u64)
        .ok_or_else(Full::here)
}

/// What is left of `amount` damage that `sources` tokens of a stack, or 1 source, deal together, once
/// half of what each of them deals, rounded up, is prevented or not dealt. Where a shield took some of
/// what the first tokens deal, some of them deal 1 more than the others.
pub(super) fn half<L: Layout>(amount: L::Count, sources: u64) -> Result<L::Count, Full> {
    let (amount, sources) = (amount.to_u64(), sources.max(1));
    let (each, one_more) = (amount / sources, amount % sources);
    let left = one_more * (each.div_ceil(2)) + (sources - one_more) * (each / 2);
    <L::Count as Number>::try_from_u64(left).ok_or_else(Full::here)
}

/// What is left of `amount` damage that `sources` tokens of a stack, or 1 source, deal together, once
/// all but `n` of what each of them deals is prevented.
pub(super) fn all_but<L: Layout>(amount: L::Count, n: u8, sources: u64) -> Result<L::Count, Full> {
    let kept = u64::from(n).saturating_mul(sources);
    <L::Count as Number>::try_from_u64(amount.to_u64().min(kept)).ok_or_else(Full::here)
}

#[cfg(test)]
mod tests {
    use super::half;
    use crate::layout::Large;

    /// A shield took 1 of what three tokens deal together, so one of them deals 1 less.
    #[test]
    fn each_token_of_a_stack_halves_what_it_still_deals() {
        for (amount, left) in [(2, 0), (8, 3), (9, 3), (6, 3)] {
            assert_eq!(half::<Large>(amount, 3).unwrap(), left);
        }
    }
}
