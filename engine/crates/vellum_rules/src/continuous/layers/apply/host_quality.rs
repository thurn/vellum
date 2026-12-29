//! Sharing a quality with the equipped or enchanted permanent, as a static ability asks it.
//!
//! Implements: none. Applies the parent module's rules to one comparison.

use vellum_card::{StatValue, Types};
use vellum_kernel::Number as _;
use vellum_kernel::derive::Rederive;

use super::Reader;
use crate::filter::Filter;
use crate::layout::Layout;
use crate::state::Derived;
use crate::table::GameTable;

/// Whether the permanent with the results `d` has a color, or a creature type, in common with the
/// permanent that the ability's source is attached to, as the layers before have left both: "creatures
/// that share a color with equipped creature". The host shares with itself, and a colorless host, or
/// one with no creature type, shares nothing. False while the source is attached to nothing.
#[cold]
#[inline(never)]
pub(super) fn shares_with_host<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    d: &Derived<L>,
    by: Reader,
) -> bool {
    let host = by
        .at
        .and_then(|at| s.object(s.battlefield()[at]).attached_to())
        .and_then(|host| s.battlefield_position(host))
        .map(|host| &s.rows()[host]);
    host.is_some_and(|host| {
        if matches!(filter, Filter::SharesColorWithObjects(_)) {
            host.colors.intersects(d.colors)
        } else {
            vellum_kernel::filter::subtypes_share_creature_type(t, host.subtypes, d.subtypes)
        }
    })
}

/// Whether a creature's derived power matches `StatValue::Odd` or `StatValue::Even`.
pub(super) fn power_parity<L: Layout>(d: &Derived<L>, value: StatValue) -> bool {
    matches!(value, StatValue::Even | StatValue::Odd)
        && d.types.intersects(Types::CREATURE)
        && (d.power.to_i64().rem_euclid(2) != 0) == (value == StatValue::Odd)
}
