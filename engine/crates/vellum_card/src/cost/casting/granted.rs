//! [`KeyedGrants`]: the keyword costs a game's rule changes give spells, what they ask for beside
//! the other costs of spells cast from a graveyard, and how a [`Castings`] names what a cast pays.

use crate::counter::CounterKind;
use crate::effect::Condition;
use crate::filter::Filter;
use crate::mana::ManaCost;

use super::super::CostPart;

use super::{CastingKind, CastingOption, Castings, CostKeyword};

/// The keyword of a [`KeyedGrant`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GrantedKeyword {
    /// One of the table's, which [`crate::Governed::KeyedCost`] gives some spells.
    Keyed(CostKeyword),
    /// Warp, which [`crate::Governed::GrantWarp`] gives some cards in a hand.
    Warp,
}

/// A keyword and its cost that a rule change gives some spells
/// ([`crate::Governed::KeyedCost`]), as "web-slinging {G}{W}{U}", or some cards in a hand
/// ([`crate::Governed::GrantWarp`]), as "warp {2}{R}".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyedGrant {
    pub keyword: GrantedKeyword,
    pub cost: ManaCost,
}

impl KeyedGrant {
    /// The casting option that a cast for this cost pays, as though the face listed it.
    pub const fn option(self) -> CastingOption {
        match self.keyword {
            GrantedKeyword::Keyed(keyword) => CastingOption::keyed(keyword, self.cost),
            GrantedKeyword::Warp => CastingOption::warp(self.cost),
        }
    }

    /// The kind of cost it is.
    pub const fn kind(self) -> Option<CastingKind> {
        match self.keyword {
            GrantedKeyword::Keyed(keyword) => keyword.kind(),
            GrantedKeyword::Warp => Some(CastingKind::Warp),
        }
    }

    /// The keyword's own condition on the cast.
    pub const fn condition(self) -> Option<&'static Condition> {
        match self.keyword {
            GrantedKeyword::Keyed(keyword) => keyword.condition(),
            GrantedKeyword::Warp => None,
        }
    }

    /// The place its keyword has among a game's grants ([`KeyedGrants`]).
    const fn place(self) -> usize {
        match self.keyword {
            GrantedKeyword::Keyed(_) => 0,
            GrantedKeyword::Warp => 1,
        }
    }
}

/// What a rule change that lets a player cast spells from their graveyard asks for beside their
/// other costs ([`crate::Governed::CastFromGraveyard`]), where it is paid with objects: "by
/// foraging in addition to paying their other costs". A cast pays it as the option
/// [`CastingOption::FromGraveyard`] that a face may list for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GraveyardGrant {
    /// The spells that may be cast so.
    pub spells: Filter,
    pub parts: &'static [CostPart],
    pub enters_with: Option<CounterKind>,
}

impl GraveyardGrant {
    /// The most ways one can be paid: forage's two.
    pub const MOST_WAYS: u8 = 2;

    /// The casting option that a cast paying it the way numbered `way` pays: a choice of costs
    /// ([`CostPart::OneOf`]) has a way for each of its costs, announced with the cast (see CR
    /// 601.2b), and any other cost has one.
    pub fn option(self, way: u8) -> Option<CastingOption> {
        let parts = match self.parts {
            [CostPart::OneOf(ways)] => ways.get(usize::from(way))?.parts(),
            parts => (way == 0).then_some(parts)?,
        };
        Some(CastingOption::FromGraveyard {
            only_if: None,
            parts,
            enters_with: self.enters_with,
        })
    }

    /// The numbers of the ways to pay it ([`GraveyardGrant::option`]).
    pub fn ways(self) -> impl Iterator<Item = u8> {
        (0..Self::MOST_WAYS).filter(move |&way| self.option(way).is_some())
    }

    /// Whether a cast that pays it has its player forage.
    pub fn is_forage(self) -> bool {
        self.parts.iter().any(CostPart::is_forage)
    }
}

/// The distinct [`KeyedGrant`]s of a game's cards: number 0 is a keyword of the
/// [`CostKeyword`] table and number 1 is warp. A game's card table finds them once, so a cast says which it pays by its number
/// alone and its cost is read without the rule change, which may end before it is paid: the
/// permanent that makes it may be the creature returned. The [`GraveyardGrant`] of the game is
/// beside them for the same reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyedGrants(
    [Option<KeyedGrant>; KeyedGrants::MOST],
    Option<GraveyardGrant>,
);

impl KeyedGrants {
    /// The most a game has: a [`Castings`] has one code for a keyword of the table and one for
    /// warp, so a card that gives a second different one of either needs a wider [`Castings`].
    pub const MOST: usize = 2;
    pub const NONE: KeyedGrants = KeyedGrants([None; KeyedGrants::MOST], None);

    /// Adds `grant` unless it is there already; whether there was room for it.
    #[must_use]
    pub fn add(&mut self, grant: KeyedGrant) -> bool {
        *self.0[grant.place()].get_or_insert(grant) == grant
    }

    /// Adds `grant` unless it is there already; whether there was room for it, as a [`Castings`]
    /// has codes for the ways of one.
    #[must_use]
    pub fn add_graveyard(&mut self, grant: GraveyardGrant) -> bool {
        *self.1.get_or_insert(grant) == grant
    }

    /// What the game's rule changes ask for beside the other costs of a spell cast from a
    /// graveyard, if one does.
    #[inline]
    pub fn graveyard(&self) -> Option<GraveyardGrant> {
        self.1
    }

    /// The grant numbered `number`.
    pub fn get(&self, number: u8) -> Option<KeyedGrant> {
        self.0.get(usize::from(number)).copied().flatten()
    }

    /// Each grant with its number.
    pub fn iter(&self) -> impl Iterator<Item = (u8, KeyedGrant)> + '_ {
        (0..)
            .zip(self.0)
            .filter_map(|(number, grant)| Some((number, grant?)))
    }
}

impl Castings {
    /// The bits of a cast for a keyword cost a rule change gives: those of [`Castings::FREE`]
    /// and [`Castings::GRANTED_MAYHEM`], which are alternative costs, so no cast pays both of
    /// them (see CR 118.9a). Retrace is an additional cost, so the bits of
    /// [`Castings::GRANTED_RETRACE`] may be set with these.
    const KEYED: u8 = Castings::FREE.0 | Castings::GRANTED_MAYHEM.0;

    /// The bits of a cast for the warp cost a rule change gives: those of [`Castings::ESCAPE`]
    /// and [`Castings::GRANTED_MAYHEM`], two alternative costs too. Warp is cast from a hand
    /// (see CR 702.185a), so never with a retrace.
    const WARP: u8 = Castings::ESCAPE.0 | Castings::GRANTED_MAYHEM.0;

    /// The same options, cast for the keyword cost a rule change gives that is numbered
    /// `number` among the game's ([`KeyedGrants`]).
    #[must_use]
    pub const fn with_keyed(self, number: u8) -> Castings {
        assert!(
            (number as usize) < KeyedGrants::MOST,
            "no such granted keyword cost"
        );
        assert!(
            !self.is_free()
                && !self.escapes()
                && !self.has_granted_mayhem()
                && !self.has_granted_harmonize()
                && self.granted_keyed().is_none(),
            "one alternative cost at most"
        );
        if number == 0 {
            Castings(self.0 | Castings::KEYED)
        } else {
            assert!(!self.retraces(), "warp is cast from a hand");
            Castings(self.0 | Castings::WARP)
        }
    }

    /// The number of the keyword cost a rule change gives that the cast pays
    /// ([`Castings::with_keyed`]).
    pub const fn granted_keyed(self) -> Option<u8> {
        if self.0 & Castings::KEYED == Castings::KEYED {
            Some(0)
        } else if self.pays_granted_warp() {
            Some(1)
        } else {
            None
        }
    }

    /// The codes of a cast from a graveyard for what a rule change asks beside its other costs,
    /// by way ([`GraveyardGrant::option`]): the bits of [`Castings::GRANTED_HARMONIZE`] with those
    /// of [`Castings::GRANTED_MAYHEM`] or [`Castings::ESCAPE`]. Two of those are alternative costs,
    /// so no other cast has both.
    const GRAVEYARD_WAYS: [Castings; GraveyardGrant::MOST_WAYS as usize] = [
        Castings(Castings::GRANTED_HARMONIZE.0 | Castings::GRANTED_MAYHEM.0),
        Castings(Castings::GRANTED_HARMONIZE.0 | Castings::ESCAPE.0),
    ];

    /// The same options, cast from a graveyard for what a rule change asks beside the other costs,
    /// paid the way numbered `way` ([`GraveyardGrant::option`]).
    #[must_use]
    pub const fn with_graveyard_way(self, way: u8) -> Castings {
        assert!(
            self.0 & Castings::UNLISTED == 0,
            "one way that no face lists at most"
        );
        Castings(self.0 | Castings::GRAVEYARD_WAYS[way as usize].0)
    }

    /// The number of the way a cast pays what a rule change asks beside its other costs
    /// ([`Castings::with_graveyard_way`]).
    pub const fn graveyard_way(self) -> Option<u8> {
        let code = self.0 & Castings::UNLISTED;
        if code == Castings::GRAVEYARD_WAYS[0].0 {
            Some(0)
        } else if code == Castings::GRAVEYARD_WAYS[1].0 {
            Some(1)
        } else {
            None
        }
    }

    /// Whether the cast pays the warp cost a rule change gives ([`crate::Governed::GrantWarp`]).
    #[inline]
    pub const fn pays_granted_warp(self) -> bool {
        self.0 & Castings::UNLISTED == Castings::WARP
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CastingKind, CastingOption, Cost, Face, mana};

    fn grant(cost: &'static str) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::Keyed(CostKeyword::WebSlinging),
            cost: mana(cost),
        }
    }

    #[test]
    fn a_granted_cost_is_told_from_the_other_granted_casts() {
        for (costs, retraces) in [
            (Castings::only(1).with_keyed(0), false),
            (Castings::only(1).with_retrace().with_keyed(0), true),
            (Castings::only(1).with_keyed(0).with_retrace(), true),
        ] {
            assert_eq!(costs.granted_keyed(), Some(0));
            assert_eq!(costs.retraces(), retraces);
            assert!(!costs.is_free() && !costs.escapes() && !costs.has_granted_mayhem());
            assert!(costs.contains(crate::CastingIx::new(1)));
            assert_eq!(costs.indices().count(), 1);
        }
        for costs in [
            Castings::NONE,
            Castings::FREE,
            Castings::ESCAPE,
            Castings::GRANTED_RETRACE,
            Castings::GRANTED_MAYHEM,
            Castings::GRANTED_HARMONIZE,
        ] {
            assert_eq!(costs.granted_keyed(), None);
        }
    }

    #[test]
    fn a_granted_warp_cost_is_told_from_the_other_granted_casts() {
        let costs = Castings::only(1).with_keyed(1);
        assert_eq!(costs.granted_keyed(), Some(1));
        assert!(costs.pays_granted_warp());
        assert!(!costs.is_free() && !costs.escapes() && !costs.has_granted_mayhem());
        assert!(!costs.retraces());
        assert_eq!(costs.indices().count(), 1);
        assert!(!Castings::NONE.with_keyed(0).pays_granted_warp());
        assert!(!costs.has_granted_harmonize());
        assert!(!Castings::GRANTED_HARMONIZE.pays_granted_warp());
        assert!(!Castings::GRANTED_RETRACE.with_keyed(0).pays_granted_warp());

        let warp = |cost| KeyedGrant {
            keyword: GrantedKeyword::Warp,
            cost: mana(cost),
        };
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(warp("{2}{R}")));
        assert_eq!(grants.iter().collect::<Vec<_>>(), [(1, warp("{2}{R}"))]);
        assert!(grants.add(grant("{G}{W}{U}")), "a place of its own");
        assert!(!grants.add(warp("{B}")), "no room for a second");
        let costs = Castings::NONE.with_keyed(1);
        let paid: Vec<_> = costs.paid(&Face::EMPTY, &grants).collect();
        assert_eq!(paid, [CastingOption::warp(mana("{2}{R}"))]);
        assert!(
            costs
                .kinds(&Face::EMPTY, &grants)
                .contains(CastingKind::Warp)
        );
    }

    #[test]
    fn a_cast_from_a_graveyard_pays_one_way_to_forage() {
        let mut grants = KeyedGrants::NONE;
        let forage = GraveyardGrant {
            spells: Filter::Any,
            parts: &[CostPart::FORAGE],
            enters_with: Some(CounterKind::Finality),
        };
        assert!(grants.add_graveyard(forage) && grants.add_graveyard(forage));
        assert!(!grants.add_graveyard(GraveyardGrant {
            enters_with: None,
            ..forage
        }));
        assert_eq!(forage.ways().collect::<Vec<_>>(), [0, 1]);
        for (way, cost) in [(0, Cost::FORAGE_EXILE), (1, Cost::FORAGE_SACRIFICE)] {
            let costs = Castings::only(1).with_graveyard_way(way);
            assert_eq!(costs.graveyard_way(), Some(way));
            assert!(!costs.is_free() && !costs.escapes() && !costs.retraces());
            assert!(!costs.has_granted_mayhem() && !costs.has_granted_harmonize());
            assert!(!costs.discards_instead() && costs.granted_keyed().is_none());
            let paid: Vec<_> = costs.paid(&Face::EMPTY, &grants).collect();
            assert_eq!(
                paid,
                [CastingOption::FromGraveyard {
                    only_if: None,
                    parts: cost.parts(),
                    enters_with: Some(CounterKind::Finality),
                }]
            );
        }
        for costs in [
            Castings::FREE,
            Castings::ESCAPE,
            Castings::GRANTED_RETRACE,
            Castings::GRANTED_MAYHEM,
            Castings::GRANTED_HARMONIZE,
            Castings::DISCARD_INSTEAD,
            Castings::NONE.with_keyed(0),
            Castings::NONE.with_keyed(1),
        ] {
            assert_eq!(costs.graveyard_way(), None);
        }
    }

    #[test]
    fn a_cast_pays_the_grant_it_numbers() {
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(grant("{G}{W}{U}")));
        assert!(grants.add(grant("{G}{W}{U}")), "the same grant again");
        assert!(!grants.add(grant("{B}")), "no room for a second");
        let costs = Castings::NONE.with_keyed(0);
        let paid: Vec<_> = costs.paid(&Face::EMPTY, &grants).collect();
        assert_eq!(
            paid,
            [CastingOption::keyed(
                CostKeyword::WebSlinging,
                mana("{G}{W}{U}")
            )]
        );
        assert!(
            costs
                .kinds(&Face::EMPTY, &grants)
                .contains(CastingKind::WebSlinging)
        );
    }
}
