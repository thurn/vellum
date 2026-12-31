//! Which filters compare names with their source.

use crate::effect::Objects;
use crate::filter::Filter;

impl Filter {
    /// Whether it asks for a name that the ability's source gives ([`Filter::SameNameAs`] of
    /// [`Objects::This`] or [`Objects::ExiledWithThis`]), itself or through a filter it is made
    /// of: "target creature with the same name as this creature" ([CR 201.2a]), "target spell
    /// with the same name as a card exiled with this creature". Whoever reads the filter of a
    /// target passes the source as X, as `vellum_kernel::filter::object_as_x` writes it. With X 0
    /// there is no source, and nothing passes.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    pub const fn reads_names_from_source(&self) -> bool {
        if let Filter::SameNameAs(Objects::This | Objects::ExiledWithThis) = self {
            true
        } else if let Filter::Not(filter) = self {
            filter.reads_names_from_source()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].reads_names_from_source() {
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
