//! Whether putting counters of a kind on a target, or removing them, helps or harms it.

use super::ToneAcc;
use crate::counter::CounterKind;
use crate::target::TargetTone;

pub(super) fn counter_tone(kind: CounterKind, removing: bool) -> ToneAcc {
    let base = match kind.name() {
        "-0/-1" | "-0/-2" | "-1/-0" | "-1/-1" | "-2/-1" | "-2/-2" | "blight" | "corruption"
        | "death" | "decayed" | "depletion" | "despair" | "doom" | "dread" | "fade"
        | "finality" | "pain" | "petrification" | "plague" | "poison" | "rad" | "rust"
        | "slumber" | "stun" | "trap" | "void" => Some(TargetTone::Harmful),
        "+1/+1" | "shield" | "loyalty" | "energy" | "experience" | "charge" | "divinity" => {
            Some(TargetTone::Beneficial)
        }
        _ if kind.is_keyword() => Some(TargetTone::Beneficial),
        _ => None,
    };
    match (base, removing) {
        (Some(TargetTone::Harmful), false) | (Some(TargetTone::Beneficial), true) => {
            ToneAcc::One(TargetTone::Harmful)
        }
        (Some(TargetTone::Beneficial), false) | (Some(TargetTone::Harmful), true) => {
            ToneAcc::One(TargetTone::Beneficial)
        }
        (None, _) => ToneAcc::None,
    }
}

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
