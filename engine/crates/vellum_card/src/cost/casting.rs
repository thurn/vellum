//! The ways a spell may be cast besides paying its mana cost: alternative and additional
//! costs, and which of them a cast paid.

use super::CostPart;
use crate::characteristics::Types;
use crate::definition::Face;
use crate::filter::Filter;
use crate::index::CastingIx;
use crate::mana::ManaCost;

mod creature_types;
mod face_costs;
mod granted;
mod granted_castings;
mod keyed;
mod kinds;
mod option;
mod past_list;

pub use face_costs::FaceCosts;
pub use granted::{
    AddedBy, AddedGrant, GrantedKeyword, KeyedGrant, KeyedGrants, KeyedPlace,
    foretell_cost_for_less,
};
pub use keyed::{CastWindow, CostKeyword, ReducedBy, ReducingKeyword, RewritingKeyword};
pub use kinds::{CastingKind, CastingKinds};
pub use option::{
    AnyNumber, BARGAIN_PARTS, CASUALTY_PARTS, CASUALTY_X_COPIES, CASUALTY_X_PARTS, CONSPIRE_PARTS,
    COPY_ON_CAST, CastingOption, ESCAPE_EXILES, OptionKind, OptionTrigger, RETRACE_PARTS,
    STICKER_KICKER_PARTS, TEAMWORK_PARTS, escape_exiles,
};
pub use past_list::AddedKeyword;

/// What a granted emerge sacrifices.
const GRANTED_EMERGE_PARTS: &[CostPart] = &[CostPart::sacrifice(Filter::Types(Types::CREATURE))];

/// A mana cost reduced by `less` generic mana ([CR 118.7a](https://yawgatog.com/resources/magic-rules/#R1187a)):
/// "Effects that reduce a cost by an amount of generic mana affect only the generic mana component
/// of that cost."
pub const fn reduced_mana_cost(printed: ManaCost, less: u8) -> ManaCost {
    ManaCost {
        generic: printed.generic.saturating_sub(less),
        ..printed
    }
}

impl KeyedGrant {
    /// Granted miracle ([`GrantedKeyword::MiracleReduced`]) for the drawn card's mana cost less
    /// `less` generic mana.
    pub const fn miracle_reduced(less: u8) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::MiracleReduced(less),
            cost: ManaCost::NONE,
            parts: &[],
        }
    }
}

impl KeyedGrants {
    /// The number and grant of each miracle that this game's cards give, fixed or reduced.
    pub fn miracle_grants(&self) -> impl Iterator<Item = (u8, KeyedGrant)> + '_ {
        self.iter().filter(|&(_, grant)| {
            matches!(
                grant.keyword,
                GrantedKeyword::Miracle | GrantedKeyword::MiracleReduced(_)
            )
        })
    }
}

/// A set of a face's casting options ([`Face::casting`]): those chosen for one cast, as its
/// decision option and stack entry record them. A bit for each option the face lists, then one for
/// each option that a rule change gives the spell ([`Castings::with_granted`]), at
/// most [`Castings::MOST`] together, and above them a code of four bits for a way of casting that no
/// face lists: [`Castings::FREE`] for a cast without paying its mana cost that a rule change
/// gives, [`Castings::with_keyed`] for a cast for a keyword cost that a rule change gives, and
/// [`Castings::ESCAPE`], [`Castings::GRANTED_RETRACE`], [`Castings::GRANTED_MAYHEM`] and
/// [`Castings::GRANTED_HARMONIZE`] for a cast with the ability an effect grants the card, and
/// [`Castings::DISCARD_INSTEAD`] for a cast an effect lets its controller pay for by discarding a
/// card, and [`Castings::GRANTED_EMERGE`] for a cast with the emerge a rule change gives the
/// spell. The second byte is what a permission asks beside the other costs
/// ([`Castings::with_added_way`]), which is paid with any of those.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Castings(u8, u8);

// The code of a way no face lists is above the face's options, and the free cast and the
// granted escape keep the bits that saved scenarios hold.
const _: () = assert!(
    Castings::UNLISTED == !((1 << Castings::MOST) - 1)
        && Castings::FREE.0 == 1 << 6
        && Castings::ESCAPE.0 == 1 << 7
);

impl Castings {
    pub const NONE: Castings = Castings(0, 0);
    /// The fuse option of the combined spell characteristics.
    pub const FUSE: Castings = Castings::only(0);

    /// The most options a face lists: the last four bits are [`Castings::UNLISTED`].
    pub const MOST: usize = 4;

    /// The bits of the code of a way of casting that no face lists. A cast has at most one
    /// such way, except that a granted keyword cost may be paid with a granted retrace.
    const UNLISTED: u8 = 0b1111_0000;

    /// The places of what the code of a way that no face lists pays, and then of what a permission
    /// asks beside the other costs ([`Castings::given`]).
    const WAYS: u8 = 3;

    /// Cast without paying its mana cost, the alternative cost a rule change in force gives
    /// ([`crate::Governed::AlternativeCost`]), as Omniscience's "You may cast spells from your
    /// hand without paying their mana costs." It lists no option of the face, and no
    /// alternative cost of the face is paid with it (see CR 118.9a).
    pub const FREE: Castings = Castings(1 << 6, 0);

    /// Cast with the escape an effect grants the card ([`CastingOption::Escape`]), its cost
    /// the card's mana cost and [`ESCAPE_EXILES`].
    pub const ESCAPE: Castings = Castings(1 << 7, 0);

    /// Cast with the retrace an effect grants the card, as Six's "nonland permanent cards in
    /// your graveyard have retrace" and Wrenn and Six's emblem grant it: from a graveyard, for
    /// its mana cost, with [`crate::cost::RETRACE_PARTS`] as an additional cost
    /// ([CR 702.81a](https://yawgatog.com/resources/magic-rules/#R70281a)): "'Retrace' means
    /// 'You may cast this card from your graveyard by discarding a land card as an additional
    /// cost to cast it.'" [`Castings::FREE`] and [`Castings::ESCAPE`] are both alternative
    /// costs, so no cast has both of their bits, and this is the value with both set.
    pub const GRANTED_RETRACE: Castings = Castings(Castings::FREE.0 | Castings::ESCAPE.0, 0);

    /// Cast with the mayhem an effect grants the card ([`crate::Modification::GrantMayhem`]):
    /// from a graveyard, by the player who discarded it this turn, for a mayhem cost equal to
    /// the card's mana cost.
    pub const GRANTED_MAYHEM: Castings = Castings(1 << 5, 0);

    /// Cast with the harmonize an effect grants the card
    /// ([`crate::GraveyardKeyword::Harmonize`]): from a graveyard, for a harmonize cost equal to
    /// the card's mana cost.
    pub const GRANTED_HARMONIZE: Castings = Castings(1 << 4, 0);

    /// Cast by discarding a card rather than paying its mana cost, as an effect lets its
    /// controller, an alternative cost
    /// ([CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)): "An alternative cost is
    /// a cost listed in a spell's text, or applied to it from another effect, that its
    /// controller may pay rather than paying the spell's mana cost." No cast is both free and
    /// for a harmonize cost, so this is the code with both bits set.
    pub const DISCARD_INSTEAD: Castings =
        Castings(Castings::FREE.0 | Castings::GRANTED_HARMONIZE.0, 0);
    /// Cast with the emerge a rule change gives the spell ([`crate::Governed::GrantEmerge`]):
    /// for an emerge cost equal to its mana cost, sacrificing a creature
    /// ([CR 702.119a](https://yawgatog.com/resources/magic-rules/#R702119a)): "You may cast this
    /// spell by paying [cost] and sacrificing a creature rather than paying its mana cost". This is
    /// the last code of the four bits: the bits of [`Castings::GRANTED_RETRACE`] and
    /// [`Castings::GRANTED_HARMONIZE`]. So none is left for a cast that pays it with a granted
    /// retrace, and that cast is not offered. A retrace the face prints is one of its options, and
    /// is paid with it.
    pub const GRANTED_EMERGE: Castings = Castings(
        Castings::GRANTED_RETRACE.0 | Castings::GRANTED_HARMONIZE.0,
        0,
    );

    /// The option at index `i` in [`Face::casting`] alone, counting from 0, as a scenario
    /// writes it.
    pub const fn only(i: u8) -> Castings {
        assert!((i as usize) < Castings::MOST, "four options at most");
        Castings(1 << i, 0)
    }

    /// The same options, with the option at index `i` in [`Face::casting`] too, counting from 0.
    #[must_use]
    pub const fn with(self, i: u8) -> Castings {
        assert!((i as usize) < Castings::MOST, "four options at most");
        Castings(self.0 | (1 << i), self.1)
    }

    /// The same options but the one the face lists at `i`.
    #[must_use]
    pub const fn without(self, i: u8) -> Castings {
        Castings(self.0 & !Castings::only(i).0, self.1)
    }

    /// Every set of `face`'s options, the empty one first.
    pub fn subsets(face: &Face) -> impl Iterator<Item = Castings> {
        let n = face.casting.len();
        debug_assert!(n <= Castings::MOST);
        (0..(1u8 << n)).map(|bits| Castings(bits, 0))
    }

    /// The same options, with the granted escape too.
    #[must_use]
    pub const fn with_escape(self) -> Castings {
        Castings(self.0 | Castings::ESCAPE.0, self.1)
    }

    /// The same options, with the granted retrace too ([`Castings::GRANTED_RETRACE`]).
    #[must_use]
    pub const fn with_retrace(self) -> Castings {
        assert!(
            !self.has_granted_emerge(),
            "no code for a granted emerge with a granted retrace"
        );
        Castings(self.0 | Castings::GRANTED_RETRACE.0, self.1)
    }

    /// The same options, with the granted mayhem too ([`Castings::GRANTED_MAYHEM`]).
    #[must_use]
    pub const fn with_mayhem(self) -> Castings {
        Castings(self.0 | Castings::GRANTED_MAYHEM.0, self.1)
    }

    /// The same options, with the granted harmonize too ([`Castings::GRANTED_HARMONIZE`]).
    #[must_use]
    pub const fn with_harmonize(self) -> Castings {
        Castings(self.0 | Castings::GRANTED_HARMONIZE.0, self.1)
    }

    /// The same options, cast with the granted emerge too ([`Castings::GRANTED_EMERGE`]).
    #[must_use]
    pub const fn with_emerge(self) -> Castings {
        assert!(
            self.0 & Castings::UNLISTED == 0,
            "one way that no face lists at most"
        );
        Castings(self.0 | Castings::GRANTED_EMERGE.0, self.1)
    }

    /// Whether it is a cast with the emerge a rule change gives ([`Castings::GRANTED_EMERGE`]).
    pub const fn has_granted_emerge(self) -> bool {
        self.0 & Castings::UNLISTED == Castings::GRANTED_EMERGE.0
    }

    /// The same options, paying a discard rather than the mana cost.
    #[must_use]
    pub const fn with_discard_instead(self) -> Castings {
        Castings(self.0 | Castings::DISCARD_INSTEAD.0, self.1)
    }

    /// Whether it is that cast ([`Castings::DISCARD_INSTEAD`]).
    pub const fn discards_instead(self) -> bool {
        self.0 & Castings::UNLISTED == Castings::DISCARD_INSTEAD.0
    }
    /// Whether an effect gives the cast an option it pays: any way no face lists but the free
    /// cast, which pays none.
    const fn pays_given(self) -> bool {
        self.0 & Castings::UNLISTED & !Castings::FREE.0 != 0 || self.1 != 0
    }

    /// The same options, cast without paying the mana cost under a rule ([`Castings::FREE`]).
    #[must_use]
    pub const fn with_free(self) -> Castings {
        Castings(self.0 | Castings::FREE.0, self.1)
    }

    /// Whether it is a cast without paying the mana cost under a rule ([`Castings::FREE`]),
    /// and not [`Castings::GRANTED_RETRACE`], which sets that bit too.
    pub const fn is_free(self) -> bool {
        self.0 & Castings::UNLISTED == Castings::FREE.0
    }

    /// Whether it is a free cast that pays nothing a permission asks beside its other costs
    /// ([`Castings::with_added_way`]). Only such a cast may be one that a permission has its caster
    /// pay life for rather than the mana cost: a spell is cast under one permission (see CR 601.3).
    pub const fn is_free_alone(self) -> bool {
        self.is_free() && self.1 == 0
    }

    /// Whether it is a cast with the escape an effect grants ([`Castings::ESCAPE`]), and not
    /// [`Castings::GRANTED_RETRACE`], which sets that bit too.
    pub const fn escapes(self) -> bool {
        self.0 & Castings::UNLISTED == Castings::ESCAPE.0
    }

    /// Whether it is a cast with the retrace an effect grants ([`Castings::GRANTED_RETRACE`]),
    /// for the face's mana cost or for a granted keyword cost.
    pub const fn retraces(self) -> bool {
        // A granted emerge's code holds these two bits too.
        self.0 & Castings::GRANTED_RETRACE.0 == Castings::GRANTED_RETRACE.0
            && !self.has_granted_emerge()
    }

    /// Whether it is a cast with the mayhem an effect grants ([`Castings::GRANTED_MAYHEM`]).
    pub const fn has_granted_mayhem(self) -> bool {
        self.0 & Castings::UNLISTED == Castings::GRANTED_MAYHEM.0
    }

    /// Whether it is a cast with the harmonize an effect grants
    /// ([`Castings::GRANTED_HARMONIZE`]).
    pub const fn has_granted_harmonize(self) -> bool {
        self.0 & Castings::UNLISTED == Castings::GRANTED_HARMONIZE.0
    }

    /// Whether it pays either a printed or a granted escape cost.
    pub fn pays_escape(self, face: &Face, grants: &KeyedGrants) -> bool {
        self.escapes()
            || self.pays_granted_escape_for(grants)
            || (!self.is_empty()
                && self
                    .listed(face)
                    .any(|option| matches!(option, CastingOption::Escape { .. })))
    }

    /// Whether it pays a flashback cost printed on `face` ([`CastingOption::Flashback`]).
    pub fn pays_printed_flashback(self, face: &Face) -> bool {
        !self.is_empty()
            && self.listed(face).any(|option| {
                matches!(
                    option,
                    CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. }
                )
            })
    }

    /// Whether it has the option at `option` in [`Face::casting`].
    pub fn contains(self, option: CastingIx) -> bool {
        usize::from(option.get()) < Castings::MOST && self.0 & (1 << option.get()) != 0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0 && self.1 == 0
    }

    /// The set as a number, the form scenario files are exported in: a bitmask over
    /// [`Face::casting`] and the code of a way no face lists in the low byte, and above it the
    /// number of the way [`Castings::with_added_way`] gives, plus one.
    pub fn bits(self) -> u16 {
        u16::from_le_bytes([self.0, self.1])
    }

    /// The indices in [`Face::casting`] of its options, in order, and past the end of that list those
    /// of the options a rule change gave the spell ([`Castings::granted`]): not a way of casting
    /// ([`Castings::FREE`] and those effects grant), which the face doesn't list.
    pub fn indices(self) -> impl Iterator<Item = CastingIx> {
        (0..u8::try_from(Castings::MOST).expect("the option count fits in a byte"))
            .filter(move |&i| self.0 & (1 << i) != 0)
            .map(CastingIx::new)
    }

    /// The options `face` lists that it has, in the face's order, and none an effect gives.
    pub fn listed(self, face: &Face) -> Listed<'_> {
        Listed {
            costs: self,
            options: face.casting.iter().take(Castings::MOST).enumerate(),
        }
    }

    /// Everything the cast pays: the options `face` lists ([`Castings::listed`]), and then
    /// what an effect gives it. That is the granted escape, its cost the face's mana cost
    /// ([`CastingOption::Escape`]), the granted mayhem or harmonize, its cost the face's mana cost
    /// too ([`CostKeyword::Mayhem`], [`ReducingKeyword::Harmonize`]), the granted retrace, an
    /// additional cost ([`CastingOption::Retrace`]), or the granted keyword cost
    /// ([`KeyedGrant::option`]),
    /// one of `grants`, the game's. After it is what a permission asks beside the other costs
    /// ([`AddedGrant::option`]). Last are the options that a rule change gave the spell beside
    /// those the face lists ([`Castings::granted`]).
    #[inline]
    pub fn paid<'a>(self, face: &'a Face, grants: &'a KeyedGrants) -> Paid<'a> {
        let way = if self.pays_given() { 0 } else { Castings::WAYS };
        Paid {
            listed: self.listed(face),
            // Nearly every cast pays no given option, so its iterator only finds this range
            // empty.
            given: way..Castings::WAYS + self.granted_count(face),
            face,
            grants,
        }
    }

    /// The options an effect gives the cast, by place: the granted escape, mayhem, harmonize,
    /// retrace or discard, then the granted keyword cost or emerge cost, and then what a permission
    /// asks beside the other costs ([`AddedGrant::option`]). The places from [`Castings::WAYS`] on are the options that a rule
    /// change gives beside those the face lists.
    #[cold]
    #[inline(never)]
    fn given(self, place: u8, face: &Face, grants: &KeyedGrants) -> Option<CastingOption> {
        if place >= Castings::WAYS {
            self.granted(face)
                .nth(usize::from(place - Castings::WAYS))
                .map(|index| face.casting_option_with(index, grants))
        } else if place == 2 {
            let (grant, way) = grants.added_at(self.added_way()?)?;
            grant.option(way)
        } else if place == 1 {
            if self.has_granted_emerge() {
                Some(CastingOption::emerge(face.cost, GRANTED_EMERGE_PARTS))
            } else {
                Some(grants.get(self.granted_keyed()?)?.option_on(face))
            }
        } else if self.discards_instead() {
            Some(CastingOption::alternative(
                ManaCost::NONE,
                &option::DISCARD_INSTEAD_PARTS,
            ))
        } else if self.escapes() {
            Some(CastingOption::Escape {
                cost: face.cost,
                parts: &ESCAPE_EXILES,
            })
        } else if self.has_granted_mayhem() {
            Some(CastingOption::keyed(CostKeyword::Mayhem, face.cost))
        } else if self.has_granted_harmonize() {
            Some(CastingOption::harmonize(face.cost))
        } else {
            self.retraces().then_some(CastingOption::Retrace)
        }
    }

    /// The kinds of cost paid for `face`, mapping the first [`CastingOption::Kicker`] to
    /// [`CastingKind::Kicker`], the second to [`CastingKind::SecondKicker`], and every other
    /// option via [`CastingOption::kind`]. A keyword cost an effect gives, one of the game's
    /// `grants`, is of the same kind as a printed one.
    pub fn kinds(self, face: &Face, grants: &KeyedGrants) -> CastingKinds {
        let mut kinds = CastingKinds::NONE;
        let mut kickers = 0u8;
        for (i, &option) in face.casting.iter().enumerate() {
            let is_kicker = matches!(option, CastingOption::Kicker { .. });
            if i < Castings::MOST && self.0 & (1 << i) != 0 {
                let kind = if is_kicker {
                    Some(if kickers == 0 {
                        CastingKind::Kicker
                    } else {
                        CastingKind::SecondKicker
                    })
                } else {
                    option.kind()
                };
                if let Some(kind) = kind {
                    kinds = kinds.with(kind);
                }
            }
            if is_kicker {
                kickers += 1;
            }
        }
        if self.pays_given() {
            kinds = self.with_given_kinds(kinds, grants);
        }
        kinds
    }

    /// `kinds`, with the kind of each alternative cost an effect gives the cast.
    #[cold]
    #[inline(never)]
    fn with_given_kinds(self, mut kinds: CastingKinds, grants: &KeyedGrants) -> CastingKinds {
        if self.discards_instead() {
            kinds = kinds.with(CastingKind::Alternative);
        }
        if self.escapes() {
            kinds = kinds.with(CastingKind::Escape);
        }
        if self.has_granted_mayhem() {
            kinds = kinds.with(CastingKind::Mayhem);
        }
        if self.has_granted_emerge() {
            kinds = kinds.with(CastingKind::Emerge);
        }
        if let Some(kind) = self
            .granted_keyed()
            .and_then(|number| grants.get(number))
            .and_then(KeyedGrant::kind)
        {
            kinds = kinds.with(kind);
        }
        kinds
    }
}

/// The options of a face that a cast has ([`Castings::listed`]).
#[derive(Clone)]
pub struct Listed<'a> {
    costs: Castings,
    options: std::iter::Enumerate<std::iter::Take<std::slice::Iter<'a, CastingOption>>>,
}

impl Iterator for Listed<'_> {
    type Item = CastingOption;

    #[inline]
    fn next(&mut self) -> Option<CastingOption> {
        for (i, &option) in self.options.by_ref() {
            if self.costs.0 & (1 << i) != 0 {
                return Some(option);
            }
        }
        None
    }
}

/// Everything a cast pays ([`Castings::paid`]).
#[derive(Clone)]
pub struct Paid<'a> {
    listed: Listed<'a>,
    /// The places of the options an effect gives that are not yet read ([`Castings::given`]).
    given: std::ops::Range<u8>,
    face: &'a Face,
    grants: &'a KeyedGrants,
}

impl Iterator for Paid<'_> {
    type Item = CastingOption;

    #[inline]
    fn next(&mut self) -> Option<CastingOption> {
        if let Some(option) = self.listed.next() {
            return Some(option);
        }
        for place in self.given.by_ref() {
            let given = self.listed.costs.given(place, self.face, self.grants);
            if given.is_some() {
                return given;
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mana;

    #[test]
    fn a_cast_for_a_discard_is_told_from_the_other_granted_casts() {
        for costs in [
            Castings::NONE.with_discard_instead(),
            Castings::only(1).with_discard_instead(),
        ] {
            assert!(costs.discards_instead());
            assert!(!costs.escapes() && !costs.has_granted_mayhem() && !costs.retraces());
            assert!(!costs.is_free());
            assert_eq!(costs.granted_keyed(), None);
        }
        for costs in [
            Castings::NONE,
            Castings::FREE,
            Castings::ESCAPE,
            Castings::GRANTED_RETRACE,
            Castings::GRANTED_MAYHEM,
            Castings::GRANTED_HARMONIZE,
            Castings::NONE.with_keyed(0),
            Castings::NONE.with_keyed(1),
            Castings::NONE.with_added_way(0),
            Castings::NONE.with_added_way(1),
        ] {
            assert!(!costs.discards_instead());
        }
    }

    #[test]
    fn a_granted_emerge_is_told_from_the_other_granted_casts() {
        static CREATURE: Face = Face::EMPTY
            .cost(mana("{3}{G}"))
            .casting(&[CastingOption::Gift, CastingOption::Bargain]);
        let emerge = CastingOption::emerge(mana("{3}{G}"), GRANTED_EMERGE_PARTS);
        for listed in [Castings::NONE, Castings::only(1)] {
            let costs = listed.with_emerge();
            assert!(costs.has_granted_emerge());
            assert!(!costs.is_free() && !costs.escapes() && !costs.discards_instead());
            assert!(!costs.has_granted_mayhem() && !costs.has_granted_harmonize());
            assert!(!costs.retraces());
            assert_eq!(costs.added_way(), None);
            assert_eq!(costs.granted_keyed(), None);
            assert_eq!(
                costs
                    .paid(&CREATURE, &KeyedGrants::NONE)
                    .collect::<Vec<_>>(),
                listed.listed(&CREATURE).chain([emerge]).collect::<Vec<_>>()
            );
            assert_eq!(
                costs.kinds(&CREATURE, &KeyedGrants::NONE),
                listed
                    .kinds(&CREATURE, &KeyedGrants::NONE)
                    .with(CastingKind::Emerge)
            );
        }
        for costs in [
            Castings::NONE,
            Castings::FREE,
            Castings::ESCAPE,
            Castings::GRANTED_RETRACE,
            Castings::GRANTED_MAYHEM,
            Castings::GRANTED_HARMONIZE,
            Castings::DISCARD_INSTEAD,
            Castings::NONE.with_keyed(0),
            Castings::NONE.with_keyed(0).with_retrace(),
            Castings::NONE.with_keyed(1),
            Castings::NONE.with_keyed(2),
            Castings::NONE.with_keyed(2).with_retrace(),
            Castings::NONE.with_keyed(3),
            Castings::NONE.with_added_way(0),
            Castings::NONE.with_added_way(1),
        ] {
            assert!(!costs.has_granted_emerge());
        }
    }

    #[test]
    fn castings_kinds_distinguishes_first_and_second_kicker() {
        static DUAL: Face = Face::EMPTY.casting(&[
            CastingOption::Kicker {
                cost: mana("{G}"),
                min_x: 0,
                parts: &[],
            },
            CastingOption::Kicker {
                cost: mana("{1}{U}"),
                min_x: 0,
                parts: &[],
            },
        ]);
        assert_eq!(
            Castings::NONE.kinds(&DUAL, &KeyedGrants::NONE),
            CastingKinds::NONE
        );
        assert_eq!(
            Castings::only(0).kinds(&DUAL, &KeyedGrants::NONE),
            CastingKinds::NONE.with(CastingKind::Kicker)
        );
        assert_eq!(
            Castings::only(1).kinds(&DUAL, &KeyedGrants::NONE),
            CastingKinds::NONE.with(CastingKind::SecondKicker)
        );
        assert_eq!(
            Castings::only(0).with(1).kinds(&DUAL, &KeyedGrants::NONE),
            CastingKinds::NONE
                .with(CastingKind::Kicker)
                .with(CastingKind::SecondKicker)
        );
    }
}
