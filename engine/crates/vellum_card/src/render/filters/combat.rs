//! A creature's combat role as an adjective: "attacking", "unblocked", "blocking", "blocked",
//! and the alternatives "attacking or blocking".

use crate::filter::Filter;

/// The adjective for a combat role filter, or `None` for any other filter.
pub(super) const fn adjective(filter: Filter) -> Option<&'static str> {
    match filter {
        Filter::Attacking => Some("attacking"),
        Filter::Unblocked => Some("unblocked"),
        Filter::Blocking => Some("blocking"),
        Filter::Blocked => Some("blocked"),
        _ => None,
    }
}

/// The one adjective that alternatives of combat roles say together, as Divine Verdict's
/// "target attacking or blocking creature": `None` unless `filters` is exactly attacking and
/// blocking.
pub(super) fn alternatives(filters: &[Filter]) -> Option<&'static str> {
    matches!(filters, [Filter::Attacking, Filter::Blocking]).then_some("attacking or blocking")
}
