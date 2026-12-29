//! The options of a cast that its face does not list, because a rule change gives them to the spell
//! ([`crate::Governed::GrantConspire`]): the low bits of a [`Castings`] after the last option that
//! the face lists.

use super::{CastingOption, Castings};
use crate::definition::Face;
use crate::index::CastingIx;

impl Castings {
    /// The low bits, which are the options that a face lists and, after the last of them, those a
    /// rule change gives the spell.
    const LOW: u8 = !Castings::UNLISTED;

    /// What each option past a face's list is ([`Face::casting_option`]). Conspire is the only one
    /// that a rule change gives.
    pub(super) const GRANTED_OPTION: CastingOption = CastingOption::Conspire;

    /// How many options that `face` does not list a cast of it can name: what the options it lists
    /// leave of [`Castings::MOST`].
    pub const fn room(face: &Face) -> usize {
        Castings::MOST.saturating_sub(face.casting.len())
    }

    /// The same options, with the first `count` options past those that `face` lists too.
    ///
    /// # Panics
    ///
    /// If `count` is more than [`Castings::room`].
    #[must_use]
    pub const fn with_granted(self, face: &Face, count: usize) -> Castings {
        assert!(count <= Castings::room(face), "four options at most");
        Castings(self.0 | (((1 << count) - 1) << face.casting.len()))
    }

    /// The options past those that `face` lists, as bits from 0.
    #[inline]
    const fn past_list(self, face: &Face) -> u8 {
        (self.0 & Castings::LOW) >> face.casting.len()
    }

    /// How many options it has that `face` does not list and a rule change gave the spell.
    #[inline]
    #[expect(clippy::cast_possible_truncation, reason = "four bits at most are set")]
    pub const fn granted_count(self, face: &Face) -> u8 {
        self.past_list(face).count_ones() as u8
    }

    /// The indices of the options it has that `face` does not list and a rule change gave the
    /// spell, each past the end of [`Face::casting`]. [`Face::casting_option`] says what each is.
    pub fn granted(self, face: &Face) -> impl Iterator<Item = CastingIx> + use<> {
        let listed = face.casting.len();
        self.indices()
            .filter(move |index| usize::from(index.get()) >= listed)
    }
}

impl Face {
    /// The casting option that a cast of this face names by `index`: the one the face lists there,
    /// or, past the end of its list, what a rule change gave the spell.
    pub fn casting_option(&self, index: CastingIx) -> CastingOption {
        (self.casting.get(index.index()))
            .copied()
            .unwrap_or(Castings::GRANTED_OPTION)
    }

    /// Like [`Face::casting_option`], reading past-list granted options from `grants` (so granted
    /// offspring carries its mana cost).
    pub fn casting_option_with(
        &self,
        index: CastingIx,
        grants: &super::KeyedGrants,
    ) -> CastingOption {
        (self.casting.get(index.index()))
            .copied()
            .unwrap_or_else(|| grants.past_list_option(self))
    }
}

impl super::KeyedGrants {
    /// Records the offspring cost that a rule change of this game gives spells
    /// ([`crate::Governed::GrantOffspring`]); whether there was room for it.
    #[must_use]
    pub fn add_offspring(&mut self, cost: crate::mana::ManaCost) -> bool {
        match self.2 {
            None => {
                self.2 = Some(cost);
                true
            }
            Some(existing) => existing == cost,
        }
    }

    /// The offspring cost that a rule change of this game gives spells, if any.
    #[inline]
    pub const fn offspring(&self) -> Option<crate::mana::ManaCost> {
        self.2
    }

    /// The casting option that a past-list bit of [`Castings`] names for `face`: granted
    /// offspring for a permanent spell in a game with [`crate::Governed::GrantOffspring`], and
    /// otherwise granted conspire.
    #[inline]
    pub fn past_list_option(&self, face: &Face) -> CastingOption {
        if let Some(cost) = self.2
            && !face.is_instant_or_sorcery()
        {
            return CastingOption::Offspring(cost);
        }
        CastingOption::Conspire
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::KeyedGrants;

    static NONE: Face = Face::EMPTY;
    static TWO: Face = Face::EMPTY.casting(&[CastingOption::Bargain, CastingOption::Conspire]);

    #[test]
    fn an_option_past_the_list_is_conspire_and_joins_every_way_of_casting() {
        for base in [
            Castings::NONE,
            Castings::FREE,
            Castings::ESCAPE,
            Castings::GRANTED_RETRACE,
            Castings::GRANTED_MAYHEM,
            Castings::GRANTED_HARMONIZE,
            Castings::DISCARD_INSTEAD,
            Castings::GRANTED_EMERGE,
        ] {
            let costs = base.with_granted(&NONE, 2);
            assert_eq!(costs.granted_count(&NONE), 2);
            assert_eq!(base.granted_count(&NONE), 0);
            assert_eq!(
                (costs.is_free(), costs.escapes(), costs.retraces()),
                (base.is_free(), base.escapes(), base.retraces())
            );
            let without: Vec<_> = base.paid(&NONE, &KeyedGrants::NONE).collect();
            let with: Vec<_> = costs.paid(&NONE, &KeyedGrants::NONE).collect();
            assert_eq!(with[..without.len()], without[..]);
            assert_eq!(with[without.len()..], [CastingOption::Conspire; 2]);
        }
    }

    #[test]
    fn an_option_past_the_list_is_told_from_the_listed_ones() {
        assert_eq!(Castings::room(&TWO), 2);
        let costs = Castings::only(1).with_granted(&TWO, 1);
        assert_eq!(costs, Castings::only(1).with(2));
        assert_eq!(costs.listed(&TWO).count(), 1);
        let granted: Vec<_> = costs.granted(&TWO).collect();
        assert_eq!(granted, [CastingIx::new(2)]);
        assert_eq!(TWO.casting_option(granted[0]), CastingOption::Conspire);
        assert_eq!(
            TWO.casting_option(CastingIx::new(0)),
            CastingOption::Bargain
        );
        assert_eq!(costs.paid(&TWO, &KeyedGrants::NONE).count(), 2);
    }
}
