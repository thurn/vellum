//! A filter for each subtype, for a condition about the creature types a card has: prowl's
//! ([`crate::CostKeyword::Prowl`]) asks about whichever its own card prints.

use crate::characteristics::{Subtype, Types};
use crate::filter::Filter;

/// [`Filter::Subtype`] of each subtype, at its place in [`Subtype::ALL`].
static HAS: [Filter; Subtype::ALL.len()] = {
    let mut all = [Filter::Any; Subtype::ALL.len()];
    let mut i = 0;
    while i < all.len() {
        all[i] = Filter::Subtype(Subtype::ALL[i]);
        i += 1;
    }
    all
};

/// [`Filter::Subtype`] of each creature type, in the order of [`Subtype::ALL`], and
/// [`Filter::Any`] negated in the places left over, which accepts nothing.
static HAS_CREATURE_TYPE: [Filter; Subtype::ALL.len()] = {
    let mut all = [Filter::Not(&Filter::Any); Subtype::ALL.len()];
    let mut i = 0;
    while i < all.len() {
        if Subtype::ALL[i].card_type().0 & Types::CREATURE.0 != 0 {
            all[i] = Filter::Subtype(Subtype::ALL[i]);
        }
        i += 1;
    }
    all
};

/// [`Subtype::any_creature_type`].
static ANY_CREATURE_TYPE: Filter = Filter::AnyOf(&HAS_CREATURE_TYPE);

impl Subtype {
    /// The filter that accepts an object with this subtype, for a game to keep.
    pub fn filter(self) -> &'static Filter {
        &HAS[self.index()]
    }

    /// The filter that accepts an object with at least one creature type, whichever it is: what
    /// shares a creature type with an object that is every creature type
    /// ([CR 702.73a](https://yawgatog.com/resources/magic-rules/#R70273a)): "“Changeling” means “This
    /// object is every creature type.”" A face-down creature has none (see CR 708.2a).
    pub fn any_creature_type() -> &'static Filter {
        &ANY_CREATURE_TYPE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_subtype_has_its_own_filter() {
        for &subtype in &Subtype::ALL {
            assert_eq!(*subtype.filter(), Filter::Subtype(subtype));
        }
    }
}
