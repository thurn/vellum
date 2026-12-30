//! Which filters compare with the power of the creature a blocking trigger names first.

use super::{Filter, StatValue};

impl Filter {
    /// Whether this compares with [`StatValue::TriggeringPower`], itself or through a filter it
    /// is made of. The filters that hold another filter for other objects count it in
    /// [`Filter::stat_values`], and `check` refuses it in each of them.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "only a comparison, or a filter made of others, can hold the value"
    )]
    pub const fn reads_triggering_power(&self) -> bool {
        match self {
            Filter::Stat { value, .. } => matches!(value, StatValue::TriggeringPower),
            Filter::Not(filter) => filter.reads_triggering_power(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_triggering_power() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }
}
