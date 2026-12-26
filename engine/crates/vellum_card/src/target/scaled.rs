//! A number of targets that is a multiple of X.

use super::{TargetKind, TargetSpec};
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
}
