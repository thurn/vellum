//! A number of targets that is a multiple of X, or an amount the game counts.

use super::{TargetKind, TargetSpec};
use crate::effect::Amount;
use crate::filter::Filter;

impl TargetSpec {
    /// "Up to twice X target": at most `times` targets for each point of the announced X
    /// ([CR 601.2c]), as Erebos's Intervention's "Exile up to twice X target cards from
    /// graveyards" says.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    pub const fn up_to_scaled_x(times: u8, kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            x_times: times,
            ..TargetSpec::up_to_x(kind, filter)
        }
    }

    /// "Up to X target ..., where X is [amount]": at most the amount, counted as the targets are
    /// chosen ([CR 601.2c]): "Once the number of targets the spell has is determined, that number
    /// doesn't change, even if the information used to determine the number of targets does."
    /// Mogis's Marauder counts its controller's devotion to black.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    pub const fn up_to_amount(
        amount: &'static Amount,
        kind: TargetKind,
        filter: Filter,
    ) -> TargetSpec {
        TargetSpec {
            up_to_amount: Some(amount),
            ..TargetSpec::up_to_one(kind, filter)
        }
    }
}
