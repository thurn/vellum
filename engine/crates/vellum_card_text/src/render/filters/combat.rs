//! A creature's combat role as an adjective: "attacking", "unblocked", "blocking", "blocked",
//! and the alternatives "attacking or blocking".

use crate::effect::Players;
use crate::filter::Filter;

/// The combat role filters and their adjectives.
const ROLES: [(Filter, &str); 4] = [
    (Filter::Attacking, "attacking"),
    (Filter::Unblocked, "unblocked"),
    (Filter::Blocking, "blocking"),
    (Filter::Blocked, "blocked"),
];

/// The adjective for a combat role filter, or `None` for any other filter.
pub(super) fn adjective(filter: Filter) -> Option<&'static str> {
    ROLES
        .iter()
        .find(|(role, _)| *role == filter)
        .map(|&(_, word)| word)
}

/// The one adjective that alternatives of combat roles say together, as Divine Verdict's
/// "target attacking or blocking creature": `None` unless `filters` is exactly attacking and
/// blocking.
pub(super) fn alternatives(filters: &[Filter]) -> Option<&'static str> {
    matches!(filters, [Filter::Attacking, Filter::Blocking]).then_some("attacking or blocking")
}

/// Whom a creature attacks: "one of your opponents" of Oviya, Automech Artisan's "each creature
/// that's attacking one of your opponents" ([`Filter::AttackingPlayer`]).
pub(super) fn attacked(players: Players) -> &'static str {
    match players {
        Players::You => "you",
        Players::EachOpponent => "one of your opponents",
        _ => "a player",
    }
}
