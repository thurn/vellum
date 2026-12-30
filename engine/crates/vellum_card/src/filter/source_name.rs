//! Which filters compare names with their source.

use crate::effect::Objects;
use crate::filter::Filter;

impl Filter {
    /// Whether it asks for the name of the ability's source ([`Filter::SameNameAs`] of
    /// [`Objects::This`]), itself or through a filter it is made of: "target creature with the same
    /// name as this creature" ([CR 201.2a]). Whoever reads the filter of a target passes the source
    /// as X, as `vellum_kernel::filter::object_as_x` writes it. With X 0 there is no source, and
    /// nothing passes.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    pub const fn reads_source_name(&self) -> bool {
        if let Filter::SameNameAs(Objects::This) = self {
            true
        } else if let Filter::Not(filter) = self {
            filter.reads_source_name()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].reads_source_name() {
                    return true;
                }
                i += 1;
            }
            false
        } else {
            false
        }
    }
}
