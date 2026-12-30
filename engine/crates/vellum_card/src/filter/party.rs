//! The creature types that make up a party.

use super::Filter;
use crate::Subtype;

impl Filter {
    /// The four creature types a party has a place for (see CR 700.8), in the order that Oracle
    /// text names them.
    pub const PARTY: &'static [Filter] = &[
        Filter::Subtype(Subtype::Cleric),
        Filter::Subtype(Subtype::Rogue),
        Filter::Subtype(Subtype::Warrior),
        Filter::Subtype(Subtype::Wizard),
    ];

    /// "A Cleric, Rogue, Warrior, or Wizard": an object with any type of [`Filter::PARTY`].
    pub const PARTY_MEMBER: Filter = Filter::AnyOf(Filter::PARTY);
}
