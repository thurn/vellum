//! The one tone that several signals about a target come to.

use crate::target::TargetTone;

/// Accumulator for combining tone signals across sub-effects or modifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ToneAcc {
    /// No clear beneficial or harmful signal seen yet.
    None,
    /// Every signal seen so far agrees on one tone.
    One(TargetTone),
    /// Both beneficial and harmful signals were seen; falls back to neutral.
    Mixed,
}

impl ToneAcc {
    pub(super) const fn merge(self, other: Self) -> Self {
        match (self, other) {
            (Self::None, x) | (x, Self::None) => x,
            (Self::One(a), Self::One(b)) => {
                if matches!(
                    (a, b),
                    (TargetTone::Beneficial, TargetTone::Beneficial)
                        | (TargetTone::Harmful, TargetTone::Harmful)
                ) {
                    Self::One(a)
                } else {
                    Self::Mixed
                }
            }
            (Self::Mixed, _) | (_, Self::Mixed) => Self::Mixed,
        }
    }

    pub(super) const fn finish(self) -> Option<TargetTone> {
        match self {
            Self::One(tone) => Some(tone),
            Self::None | Self::Mixed => None,
        }
    }
}

/// `tone` if the target is one that the instruction acts on, which `named` says.
pub(super) const fn tone_if(named: bool, tone: TargetTone) -> ToneAcc {
    if named {
        ToneAcc::One(tone)
    } else {
        ToneAcc::None
    }
}
