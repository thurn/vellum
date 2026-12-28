//! The neighbours of the amount that a replacement of damage reads.

use vellum_card::{Replacement, Rewrite};

use crate::{Kind, leak, operands};

/// The amount that a replacement adds to damage, raises it to or prevents of it, changed. None for
/// a replacement with no such amount.
pub(super) fn amount_rewrites(
    replacement: &Replacement,
) -> Vec<(&'static str, Kind, String, Replacement)> {
    let (amount, build): (_, fn(&'static vellum_card::Amount) -> Rewrite) =
        match replacement.rewrite {
            Rewrite::PlusAmount(amount) => (amount, Rewrite::PlusAmount),
            Rewrite::AtLeast(amount) => (amount, Rewrite::AtLeast),
            Rewrite::PreventCounted(amount) => (amount, Rewrite::PreventCounted),
            Rewrite::PreventCountedPerSource(amount) => (amount, Rewrite::PreventCountedPerSource),
            Rewrite::MayPreventCounted(amount) => (amount, Rewrite::MayPreventCounted),
            _ => return Vec::new(),
        };
    let changed = operands::amounts(*amount).into_iter().map(|(name, n)| {
        let changed = Replacement {
            rewrite: build(leak(n)),
            ..*replacement
        };
        (
            "replacement rewrite",
            Kind::ReplacementRewrite,
            name,
            changed,
        )
    });
    changed.collect()
}
