//! The tone of a die roll's results table.

use super::ToneAcc;
use crate::effect::{DieResult, Effect};
use crate::index::SpecIx;
use crate::target::TargetKind;

/// What a results table does to the target: what any of its rows, or `zero_or_less`, may do.
pub(super) fn table_tone(
    zero_or_less: &'static [Effect],
    results: &'static [DieResult],
    target: SpecIx,
    kind: TargetKind,
) -> ToneAcc {
    let mut acc = Effect::Sequence(zero_or_less).tone_acc(target, kind);
    for row in results {
        acc = acc.merge(Effect::Sequence(row.effect).tone_acc(target, kind));
    }
    acc
}
