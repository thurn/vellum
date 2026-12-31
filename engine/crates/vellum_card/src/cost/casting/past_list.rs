//! The options of a cast that its face does not list, because a rule change gives them to the spell
//! ([`AddedKeyword`]), such as conspire ([`crate::Governed::GrantConspire`]): the low bits of a
//! [`Castings`] after the last option that the face lists.

use super::{CastingKind, CastingOption, Castings, KeyedGrants};
use crate::definition::Face;
use crate::index::CastingIx;
use crate::mana::ManaCost;

/// A keyword with an additional cost that a rule change gives some spells, each instance paid for
/// separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AddedKeyword {
    /// Offspring for this cost ([`crate::Governed::GrantOffspring`]).
    Offspring(ManaCost),
    /// Conspire ([`crate::Governed::GrantConspire`]).
    Conspire,
    /// Casualty N ([`crate::Governed::GrantCasualty`]).
    Casualty(u8),
    /// Sticker kicker for this cost ([`crate::Governed::GrantStickerKicker`]).
    StickerKicker(ManaCost),
}

impl AddedKeyword {
    /// The casting option that a cast paying for one instance has.
    pub const fn option(self) -> CastingOption {
        match self {
            AddedKeyword::Offspring(cost) => CastingOption::Offspring(cost),
            AddedKeyword::Conspire => CastingOption::Conspire,
            AddedKeyword::Casualty(n) => CastingOption::Casualty(n),
            AddedKeyword::StickerKicker(cost) => CastingOption::StickerKicker(cost),
        }
    }

    /// Whether a spell cast as `face` could have it. Offspring is a permanent's.
    fn may_be_on(self, face: &Face) -> bool {
        !(matches!(self, AddedKeyword::Offspring(_)) && face.is_instant_or_sorcery())
    }

    /// The order of a game's keywords, whatever the order its cards name them in.
    pub fn rank(self) -> u16 {
        match self {
            AddedKeyword::Offspring(_) => 0,
            AddedKeyword::Conspire => 1,
            AddedKeyword::Casualty(n) => 2 + u16::from(n),
            // After the largest casualty.
            AddedKeyword::StickerKicker(cost) => 0x200 + u16::from(cost.mana_value()),
        }
    }
}

impl Castings {
    /// The low bits, which are the options that a face lists and, after the last of them, those a
    /// rule change gives the spell.
    const LOW: u8 = !Castings::UNLISTED;

    /// What an option past a face's list is where the game's grants are not at hand
    /// ([`Face::casting_option`]).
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
        Castings(self.0 | (((1 << count) - 1) << face.casting.len()), self.1)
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

impl Castings {
    /// How many sticker kickers the cast of `face` pays, each of which kicks the spell once.
    pub fn sticker_kicks(self, face: &Face, grants: &KeyedGrants) -> u8 {
        self.paid(face, grants).fold(0, |kicks, option| {
            kicks + u8::from(matches!(option, CastingOption::StickerKicker(_)))
        })
    }

    /// Whether the cast of `face` pays any kicker cost, so that the spell is kicked
    /// ([CR 702.33d]): "If a spell's controller declares the intention to pay any of that spell's
    /// kicker costs, that spell has been 'kicked.'" An ability linked to a kicker that the face
    /// prints asks for that kicker's own kind instead ([`CastingKind::Kicker`]), which paying a
    /// sticker kicker is not (see CR 702.33e).
    ///
    /// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
    #[inline]
    pub fn is_kicked(self, face: &Face, grants: &KeyedGrants) -> bool {
        // Most casts pay no option at all, and legality asks this of every one of them.
        self != Castings::NONE && self.pays_a_kicker(face, grants)
    }

    /// [`Castings::is_kicked`], for a cast that pays some option.
    fn pays_a_kicker(self, face: &Face, grants: &KeyedGrants) -> bool {
        let kinds = self.kinds(face, grants);
        kinds.contains(CastingKind::Kicker)
            || kinds.contains(CastingKind::SecondKicker)
            || self.sticker_kicks(face, grants) > 0
    }
}

impl Face {
    /// The casting option that a cast of this face names by `index`: the one the face lists there,
    /// or, past the end of its list, conspire. The ability that triggers on the cast is the same
    /// for a granted casualty. [`Face::casting_option_with`] says which keyword it is.
    pub fn casting_option(&self, index: CastingIx) -> CastingOption {
        (self.casting.get(index.index()))
            .copied()
            .unwrap_or(Castings::GRANTED_OPTION)
    }

    /// Like [`Face::casting_option`], reading which keyword an option past the list is from
    /// `grants`, the game's.
    pub fn casting_option_with(
        &self,
        index: CastingIx,
        grants: &super::KeyedGrants,
    ) -> CastingOption {
        (self.casting.get(index.index()))
            .copied()
            .unwrap_or_else(|| grants.past_list_option(self, index.index() - self.casting.len()))
    }
}

impl KeyedGrants {
    /// Records a keyword that a rule change of this game gives spells; whether there was room for
    /// it. A game has one granted offspring cost at most.
    #[must_use]
    pub fn add_keyword(&mut self, keyword: AddedKeyword) -> bool {
        if self.2.contains(&Some(keyword)) {
            return true;
        }
        if matches!(keyword, AddedKeyword::Offspring(_)) && self.offspring().is_some() {
            return false;
        }
        let Some(free) = self.2.iter_mut().find(|place| place.is_none()) else {
            return false;
        };
        *free = Some(keyword);
        (self.2).sort_by_key(|place| place.map_or(u16::MAX, AddedKeyword::rank));
        true
    }

    /// The keywords that rule changes of this game give spells.
    #[inline]
    pub fn keywords(&self) -> impl Iterator<Item = AddedKeyword> + use<> {
        self.2.into_iter().flatten()
    }

    /// Whether a rule change of this game gives spells a keyword with an additional cost.
    #[inline]
    pub const fn gives_keywords(&self) -> bool {
        self.2[0].is_some()
    }

    /// The offspring cost that a rule change of this game gives spells, if any.
    #[inline]
    pub fn offspring(&self) -> Option<ManaCost> {
        self.keywords().find_map(|keyword| match keyword {
            AddedKeyword::Offspring(cost) => Some(cost),
            AddedKeyword::Conspire | AddedKeyword::Casualty(_) | AddedKeyword::StickerKicker(_) => {
                None
            }
        })
    }

    /// The keyword that the option `place` places past the list of `face` pays for. The keywords
    /// that the spell could have take the places in turn, so that each has one while there are
    /// enough: in a game that gives conspire and casualty 1, a face that lists no options has two
    /// places for each. A further instance has no place, and is not offered.
    fn past_list_keyword(&self, face: &Face, place: usize) -> Option<AddedKeyword> {
        let keywords = || self.keywords().filter(|keyword| keyword.may_be_on(face));
        let count = keywords().count();
        if count == 0 {
            return None;
        }
        keywords().nth(place % count)
    }

    /// The casting option that the option `place` places past the list of `face` is.
    pub fn past_list_option(&self, face: &Face, place: usize) -> CastingOption {
        self.past_list_keyword(face, place)
            .map_or(Castings::GRANTED_OPTION, AddedKeyword::option)
    }

    /// `costs`, paying for `count` instances of `keyword` that rule changes give a spell cast as
    /// `face`. None if a cast has no room for so many.
    pub fn with_keyword(
        &self,
        costs: Castings,
        face: &Face,
        keyword: AddedKeyword,
        count: usize,
    ) -> Option<Castings> {
        let mut places = (0..Castings::room(face))
            .filter(|&place| self.past_list_keyword(face, place) == Some(keyword));
        (0..count).try_fold(costs, |costs, _| {
            let index = face.casting.len() + places.next()?;
            Some(costs.with(u8::try_from(index).ok()?))
        })
    }

    /// How many instances of `keyword` that a rule change gave a spell cast as `face` for `costs`
    /// were paid for.
    pub fn keyword_count(&self, costs: Castings, face: &Face, keyword: AddedKeyword) -> usize {
        costs
            .granted(face)
            .filter(|index| {
                let place = index.index() - face.casting.len();
                self.past_list_keyword(face, place) == Some(keyword)
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn the_keywords_of_a_game_share_the_places_past_the_list() {
        let casualty = AddedKeyword::Casualty(1);
        let mut grants = KeyedGrants::NONE;
        assert!(!grants.gives_keywords());
        assert!(grants.add_keyword(casualty));
        let all = grants.with_keyword(Castings::NONE, &NONE, casualty, 4);
        assert_eq!(all, Some(Castings::NONE.with_granted(&NONE, 4)));
        assert_eq!(grants.with_keyword(Castings::NONE, &TWO, casualty, 3), None);

        assert!(grants.add_keyword(AddedKeyword::Conspire) && grants.add_keyword(casualty));
        let conspired = grants
            .with_keyword(Castings::NONE, &NONE, AddedKeyword::Conspire, 1)
            .expect("room for one");
        let both = grants
            .with_keyword(conspired, &NONE, casualty, 2)
            .expect("room for two");
        assert_eq!(grants.keyword_count(both, &NONE, casualty), 2);
        assert_eq!(grants.keyword_count(both, &NONE, AddedKeyword::Conspire), 1);
        let paid: Vec<_> = both.paid(&NONE, &grants).collect();
        assert_eq!(
            paid,
            [
                CastingOption::Conspire,
                CastingOption::Casualty(1),
                CastingOption::Casualty(1)
            ]
        );
    }

    /// A permanent spell can have both, as an artifact spell can where one card gives conspire to
    /// noncreature spells and another gives offspring to creature spells.
    #[test]
    fn conspire_is_told_from_offspring_on_a_permanent_spell() {
        let mut grants = KeyedGrants::NONE;
        let offspring = AddedKeyword::Offspring(ManaCost::generic(2));
        assert!(grants.add_keyword(AddedKeyword::Conspire) && grants.add_keyword(offspring));
        for keyword in [AddedKeyword::Conspire, offspring] {
            let costs = grants
                .with_keyword(Castings::NONE, &NONE, keyword, 1)
                .expect("room for one");
            let paid: Vec<_> = costs.paid(&NONE, &grants).collect();
            assert_eq!(paid, [keyword.option()]);
        }
    }
}
