//! Whether a prevention of damage helps or harms a target.

use super::{ToneAcc, is_target_recipient, tone_if};
use crate::effect::Recipients;
use crate::index::SpecIx;
use crate::target::TargetTone;

/// The tone for `target` of a prevention of damage to or by `to`. With `deals`, something follows
/// when damage is prevented, and a target that is not among `to` is the one dealt that damage.
pub(super) fn tone(to: Recipients, deals: bool, target: SpecIx) -> ToneAcc {
    if is_target_recipient(to, target) {
        ToneAcc::One(TargetTone::Beneficial)
    } else {
        tone_if(deals, TargetTone::Harmful)
    }
}
