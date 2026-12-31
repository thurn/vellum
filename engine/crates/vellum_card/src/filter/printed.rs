//! Filters that ask only what is printed on a card's face, as "nonlegendary creature cards" does.

use super::Filter;
use crate::Face;

impl Filter {
    /// Whether it asks only for card types and supertypes, which [`Filter::accepts_printed`] reads.
    pub const fn reads_printed_types(&self) -> bool {
        if let Filter::Not(filter) = self {
            filter.reads_printed_types()
        } else if let Filter::All(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if !filters[i].reads_printed_types() {
                    return false;
                }
                i += 1;
            }
            true
        } else {
            matches!(self, Filter::Types(_) | Filter::Supertypes(_))
        }
    }

    /// Whether a card with `face` up passes, by the card types and supertypes printed there. A
    /// filter that asks anything else accepts none ([`Filter::reads_printed_types`]).
    pub fn accepts_printed(&self, face: &Face) -> bool {
        if let Filter::Not(filter) = self {
            filter.reads_printed_types() && !filter.accepts_printed(face)
        } else if let Filter::All(filters) = self {
            filters.iter().all(|filter| filter.accepts_printed(face))
        } else if let Filter::Supertypes(supertypes) = self {
            face.supertypes.intersects(*supertypes)
        } else {
            matches!(self, Filter::Types(types) if face.types.intersects(*types))
        }
    }
}

impl Filter {
    /// Whether a printed face with these `subtypes` and `keywords` has at least `n` creature types
    /// ([`Filter::CreatureTypeCountAtLeast`]). Changeling is every creature type (see CR 702.73a).
    pub fn prints_creature_types(
        n: u8,
        subtypes: crate::Subtypes,
        keywords: crate::Keywords,
    ) -> bool {
        keywords.contains(crate::Keywords::CHANGELING)
            || (subtypes.iter())
                .filter(|subtype| subtype.card_type() == crate::Types::CREATURE)
                .count()
                >= usize::from(n)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Face, Filter, Supertypes, Types};

    const CARDS: Filter = Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    ]);

    #[test]
    fn nonlegendary_creature_cards_are_read_from_the_printed_face() {
        let creature = Face::EMPTY.types(Types::CREATURE);
        assert!(CARDS.reads_printed_types());
        assert!(CARDS.accepts_printed(&creature));
        assert!(!CARDS.accepts_printed(&creature.supertypes(Supertypes::LEGENDARY)));
        assert!(!CARDS.accepts_printed(&Face::EMPTY.types(Types::ARTIFACT)));
        let tapped = Filter::Not(&Filter::Tapped);
        assert!(!tapped.reads_printed_types() && !tapped.accepts_printed(&creature));
    }
}
