//! Which filters ask what an ability's source crewed.

use crate::filter::Filter;

impl Filter {
    /// Whether it asks what the ability's source crewed ([`Filter::CrewedByThisThisTurn`]).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about crewing"
    )]
    pub const fn reads_crewed_by(&self) -> bool {
        match self {
            Filter::CrewedByThisThisTurn => true,
            Filter::Not(filter) => filter.reads_crewed_by(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_crewed_by() {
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
