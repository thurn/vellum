//! Which filters ask what an ability's source dealt damage to this turn.

use crate::effect::Players;
use crate::filter::Filter;

impl Filter {
    /// Whether it asks what the ability's source dealt damage to
    /// ([`Filter::DealtDamageByThisThisTurn`]).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about what the source damaged"
    )]
    pub const fn reads_damaged_by(&self) -> bool {
        match self {
            Filter::DealtDamageByThisThisTurn => true,
            Filter::Not(filter) => filter.reads_damaged_by(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_damaged_by() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }

    /// Whether it asks which players the ability's source dealt combat damage to
    /// ([`Players::DealtCombatDamageByThisThisTurn`]).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about the players the source damaged"
    )]
    pub const fn reads_damaged_players(&self) -> bool {
        match self {
            Filter::Whose(Players::DealtCombatDamageByThisThisTurn)
            | Filter::Owned(Players::DealtCombatDamageByThisThisTurn) => true,
            Filter::Not(filter) => filter.reads_damaged_players(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_damaged_players() {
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
