//! Which filters ask for the objects of a player that a triggered ability carries.

use crate::effect::Players;
use crate::filter::Filter;

impl Filter {
    /// Whether it asks for "defending player's" objects ([`Players::DefendingPlayer`]), as only
    /// an attack trigger's target may: the reader passes the recorded player, plus one, as X.
    pub fn reads_defending_player(&self) -> bool {
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            return filters.iter().any(Filter::reads_defending_player);
        }
        if let Filter::Not(filter) = self {
            return filter.reads_defending_player();
        }
        matches!(
            self,
            Filter::Whose(Players::DefendingPlayer) | Filter::Owned(Players::DefendingPlayer)
        )
    }

    /// Whether it asks for the objects of the player a triggered ability carries, "defending
    /// player" ([`Players::DefendingPlayer`]) or "that player" ([`Players::ThatPlayer`]), as a
    /// target of that ability may: the reader passes the player, plus one, as X.
    pub const fn reads_carried_player(&self) -> bool {
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].reads_carried_player() {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        if let Filter::Not(filter) = self {
            return filter.reads_carried_player();
        }
        matches!(
            self,
            Filter::Whose(Players::ThatPlayer | Players::DefendingPlayer)
                | Filter::Owned(Players::ThatPlayer | Players::DefendingPlayer)
                | Filter::ProtectedBy(Players::ThatPlayer)
        )
    }
}
