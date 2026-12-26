//! Which filters ask what an ability's source dealt damage to this turn.

use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

impl Filter {
    /// Whether it names spells, itself or as one of several kinds of object: the "spell" of "a
    /// Giant, Wizard, or spell you controlled". A filter that names none is of permanents (see
    /// CR 109.2).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter names no zone"
    )]
    pub const fn names_spells(&self) -> bool {
        match self {
            Filter::InZone(Zone::Stack) => true,
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].names_spells() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }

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
