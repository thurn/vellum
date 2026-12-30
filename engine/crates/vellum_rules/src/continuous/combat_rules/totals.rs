//! Adding up and multiplying the mana of combat costs.
//!
//! Implements: none. The parent module owns the costs to attack and to block.

use super::{Full, ManaCost};

/// `cost` paid `n` times: what `n` creatures attacking the same player cost. [`Full`] if the
/// total has more of a symbol than a cost holds.
pub(crate) fn times<N: vellum_kernel::UnsignedNumber>(
    cost: ManaCost,
    n: u64,
) -> Result<ManaCost<N>, Full> {
    if n == 0 {
        return Ok(ManaCost {
            generic: N::ZERO,
            symbols: [0; 6],
            x: 0,
            hybrid: vellum_card::Hybrid::NONE,
        });
    }
    // No cost to attack or block has a monocolored hybrid symbol, which counts as its {2}.
    let generic = u64::from(cost.generic)
        .saturating_add(cost.hybrid.monocolored().as_generic().into())
        .checked_mul(n)
        .and_then(N::try_from_u64)
        .ok_or(Full::here())?;
    let mut symbols = [0u8; 6];
    for (dst, &src) in symbols.iter_mut().zip(cost.symbols.iter()) {
        *dst = u64::from(src)
            .checked_mul(n)
            .and_then(|v| u8::try_from(v).ok())
            .ok_or(Full::here())?;
    }
    let mut hybrid = vellum_card::Hybrid::NONE;
    for (colors, count) in cost.hybrid.pairs() {
        let pair = vellum_card::Hybrid::pair(colors).expect("a pair of a hybrid cost");
        let total = u64::from(count).checked_mul(n).ok_or(Full::here())?;
        if total > u64::from(vellum_card::Hybrid::MOST) {
            return Err(Full::here());
        }
        hybrid = hybrid.with_count(pair, u8::try_from(total).expect("bounded by Hybrid::MOST"));
    }
    let snow = u64::from(cost.snow()).saturating_mul(n);
    hybrid = hybrid.with_snow(u8::try_from(snow).map_err(|_| Full::here())?);
    if cost.hybrid.has_colorless_hybrid() {
        let each = |color| u64::from(cost.hybrid.colorless_hybrid(color)).saturating_mul(n);
        let counts = std::array::from_fn(|color| u8::try_from(each(color)).unwrap_or(u8::MAX));
        hybrid = hybrid.with_colorless_hybrid(counts);
    }
    let x = u64::from(cost.x)
        .checked_mul(n)
        .and_then(|v| u8::try_from(v).ok())
        .ok_or(Full::here())?;
    Ok(ManaCost {
        generic,
        symbols,
        x,
        hybrid,
    })
}

/// The two costs together, or [`Full`] where a count would not fit: a cost never saturates.
pub(crate) fn add_checked(a: ManaCost, b: ManaCost) -> Result<ManaCost, Full> {
    let fits = |x: u8, y: u8| x.checked_add(y).ok_or(Full::here());
    let mut sum = a;
    sum.generic = fits(a.generic, b.generic)?;
    for (i, symbol) in sum.symbols.iter_mut().enumerate() {
        *symbol = fits(a.symbols[i], b.symbols[i])?;
    }
    if a.hybrid.has_monocolored()
        || b.hybrid.has_monocolored()
        || a.hybrid.has_colorless_hybrid()
        || b.hybrid.has_colorless_hybrid()
    {
        let (hybrid, more) = a.hybrid.plus(b.hybrid);
        sum.hybrid = hybrid;
        sum.generic = fits(sum.generic, more)?;
        return Ok(sum);
    }
    for (colors, n) in b.hybrid.pairs() {
        let pair = vellum_card::Hybrid::pair(colors).expect("a pair of a hybrid cost");
        let total = a.hybrid.count(pair) + n;
        if total > vellum_card::Hybrid::MOST {
            return Err(Full::here());
        }
        sum.hybrid = sum.hybrid.with_count(pair, total);
    }
    Ok(sum)
}
