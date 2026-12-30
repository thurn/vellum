//! Which side of a block a creature is on ([`CombatSide`]), and which filters ask it.

use crate::effect::Objects;
use crate::filter::Filter;

/// Which side of a block a creature is on, from what [`Filter::InCombatWith`] says of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CombatSide {
    /// It blocks the other: "each creature blocking it" (Battle-Scarred Goblin, Gang of Elk).
    Blocking,
    /// The other blocks it: "target creature with flying blocked by this creature" (Whip Vine),
    /// "creatures it's blocking" (Wall of Vapor).
    BlockedBy,
    /// Either of the two: "blocking or blocked by" (Abu Ja'far, Alms Beast, Cromat).
    Either,
}

impl CombatSide {
    /// Whether it covers a creature that blocks the other.
    #[inline]
    pub const fn blocks(self) -> bool {
        matches!(self, CombatSide::Blocking | CombatSide::Either)
    }

    /// Whether it covers a creature that the other blocks.
    #[inline]
    pub const fn is_blocked(self) -> bool {
        matches!(self, CombatSide::BlockedBy | CombatSide::Either)
    }
}

impl Filter {
    /// Whether it asks which creatures are in a block with an object ([`Filter::InCombatWith`])
    /// or attack what it attacks ([`Filter::AttackingSameAs`]).
    /// Outside a resolution its reader passes that object: the ability's own source, or for a
    /// target what the source is attached to.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about who blocks whom"
    )]
    pub const fn reads_block(&self) -> bool {
        match self {
            Filter::InCombatWith(..) | Filter::AttackingSameAs(_) => true,
            Filter::Not(filter) => filter.reads_block(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_block() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }

    /// Whether it asks about a block with an object other than the ability's own source, which
    /// only a resolution names.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about who blocks whom"
    )]
    pub const fn reads_block_of_another(&self) -> bool {
        match self {
            Filter::InCombatWith(_, objects) | Filter::AttackingSameAs(objects) => {
                !matches!(objects, Objects::This)
            }
            Filter::Not(filter) => filter.reads_block_of_another(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_block_of_another() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }

    /// Whether it asks about a block with any object other than what the ability's source is
    /// attached to: a target's reader passes one object, so a filter that names "equipped
    /// creature" may not name another beside it.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about who blocks whom"
    )]
    pub const fn reads_block_beside_host(&self) -> bool {
        match self {
            Filter::InCombatWith(_, objects) | Filter::AttackingSameAs(objects) => {
                !matches!(objects, Objects::AttachedTo)
            }
            Filter::Not(filter) => filter.reads_block_beside_host(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_block_beside_host() {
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
