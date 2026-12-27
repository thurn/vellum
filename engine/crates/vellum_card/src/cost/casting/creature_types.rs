//! A filter for each subtype, for a condition about the creature types a card has: prowl's
//! ([`crate::CostKeyword::Prowl`]) asks about whichever its own card prints.

use crate::characteristics::Subtype;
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

impl Subtype {
    /// The filter that accepts an object with this subtype, for a game to keep.
    pub fn filter(self) -> &'static Filter {
        &HAS[self.index()]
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
