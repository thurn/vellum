//! The tone of a change to power and toughness.

use super::{TargetTone, ToneAcc};

/// The tone of "gets +X/+Y": none when one number rises and the other falls.
pub(super) fn pt_tone(power: i16, toughness: i16) -> ToneAcc {
    if power >= 0 && toughness >= 0 && (power > 0 || toughness > 0) {
        ToneAcc::One(TargetTone::Beneficial)
    } else if power <= 0 && toughness <= 0 && (power < 0 || toughness < 0) {
        ToneAcc::One(TargetTone::Harmful)
    } else {
        ToneAcc::None
    }
}
