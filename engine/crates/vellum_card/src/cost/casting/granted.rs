//! [`KeyedGrants`]: the costs a game's rule changes give spells, what they ask for beside
//! the other costs of spells cast from a graveyard, and how a [`Castings`] names what a cast pays.

use crate::counter::CounterKind;
use crate::effect::Condition;
use crate::filter::Filter;
use crate::mana::ManaCost;

use super::super::{Cost, CostPart};

use super::{CastingKind, CastingOption, Castings, CostKeyword};

/// The keyword of a [`KeyedGrant`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GrantedKeyword {
    /// One of the table's, which [`crate::Governed::KeyedCost`] gives some spells.
    Keyed(CostKeyword),
    /// Warp, which [`crate::Governed::GrantWarp`] gives some cards in a hand.
    Warp,
    /// No keyword: the cost some spells may be cast for rather than their mana cost, from
    /// whatever zone ([`crate::Governed::AlternativeCost`]), as "{W}{U}{B}{R}{G}".
    Cost,
    /// The same, for spells cast from this zone.
    CostFrom(crate::ids::Zone),
}

/// A keyword and its cost that a rule change gives some spells
/// ([`crate::Governed::KeyedCost`]), as "web-slinging {G}{W}{U}", or some cards in a hand
/// ([`crate::Governed::GrantWarp`]), as "warp {2}{R}". Or a cost that no keyword names
/// ([`crate::Governed::AlternativeCost`]).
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
            GrantedKeyword::Cost | GrantedKeyword::CostFrom(_) => {
                CastingOption::alternative(self.cost, &[])
            }
        }
    }

    /// The kind of cost it is. One that no keyword names has none: [`CastingKind::Alternative`]
    /// is the alternative cost a face prints, which is what a card that asks about it means.
    pub const fn kind(self) -> Option<CastingKind> {
        match self.keyword {
            GrantedKeyword::Keyed(keyword) => keyword.kind(),
            GrantedKeyword::Warp => Some(CastingKind::Warp),
            GrantedKeyword::Cost | GrantedKeyword::CostFrom(_) => None,
        }
    }

    /// The keyword's own condition on the cast.
    pub const fn condition(self) -> Option<&'static Condition> {
        match self.keyword {
            GrantedKeyword::Keyed(keyword) => keyword.condition(),
            GrantedKeyword::Warp | GrantedKeyword::Cost | GrantedKeyword::CostFrom(_) => None,
        }
    }

    /// Whether a spell may be cast for it from a graveyard, under a permission or for a retrace
    /// cost (see CR 702.81a): warp is cast from a hand (see CR 702.185a), and a cost of spells
    /// cast from another zone is not paid there.
    pub const fn from_graveyard(self) -> bool {
        matches!(
            self.keyword,
            GrantedKeyword::Keyed(_) | GrantedKeyword::Cost
        )
    }

    /// The place its keyword has among a game's grants ([`KeyedGrants`]).
    const fn place(self) -> usize {
        match self.keyword {
            GrantedKeyword::Keyed(_) => 0,
            GrantedKeyword::Warp => 1,
            GrantedKeyword::Cost => 2,
            GrantedKeyword::CostFrom(_) => 3,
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
/// [`CostKeyword`] table, number 1 is warp, number 2 is a cost with no keyword and number 3 is one
/// of spells cast from a named zone. A game's card table finds them once, so a cast says which it pays by its number
/// alone and its cost is read without the rule change, which may end before it is paid: the
/// permanent that makes it may be the creature returned. The [`GraveyardGrant`] of the game is
/// beside them for the same reason, and so is the evidence its cards let spells be cast for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyedGrants(
    [Option<KeyedGrant>; KeyedGrants::MOST],
    Option<GraveyardGrant>,
    Option<u8>,
);

impl KeyedGrants {
    /// The most a game has: a [`Castings`] has one code for each number, so a card that gives a
    /// second different cost of the same number needs a wider [`Castings`].
    pub const MOST: usize = 4;
    pub const NONE: KeyedGrants = KeyedGrants([None; KeyedGrants::MOST], None, None);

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

    /// Adds that spells may be cast by collecting evidence `n`
    /// ([`crate::Governed::CollectEvidenceInstead`]); whether there was room for it, as a
    /// [`Castings`] has one code for it and so names one amount.
    #[must_use]
    pub fn add_evidence(&mut self, n: u8) -> bool {
        *self.2.get_or_insert(n) == n
    }

    /// The evidence that the game's cards let spells be cast for, if some do.
    #[inline]
    pub fn evidence(&self) -> Option<u8> {
        self.2
    }

    /// The alternative cost of a cast for [`KeyedGrants::evidence`].
    pub(super) fn evidence_option(&self) -> Option<CastingOption> {
        let parts = Cost::collect_evidence(self.2?).parts();
        Some(CastingOption::alternative(ManaCost::NONE, parts))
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

    /// The bits of a cast for a cost that a rule change gives and no keyword names: those of
    /// [`Castings::KEYED`] and [`Castings::GRANTED_HARMONIZE`]. A retrace may be paid with it too.
    const COST: u8 = Castings::KEYED | Castings::GRANTED_HARMONIZE.0;

    /// The same for a cost of spells cast from a named zone, those of [`Castings::WARP`] and
    /// [`Castings::GRANTED_HARMONIZE`]: never with a retrace.
    const COST_FROM: u8 = Castings::WARP | Castings::GRANTED_HARMONIZE.0;

    /// Cast by collecting evidence rather than paying the mana cost, as a rule change lets its
    /// controller ([`crate::Governed::CollectEvidenceInstead`]), an alternative cost: the bits of
    /// [`Castings::GRANTED_RETRACE`] and [`Castings::GRANTED_HARMONIZE`]. Both cast a card from a
    /// graveyard, and no cast is offered for both, so no other cast has these bits alone. It is
    /// the last code there is, so a granted retrace is not offered for evidence.
    pub const EVIDENCE_INSTEAD: Castings =
        Castings(Castings::GRANTED_RETRACE.0 | Castings::GRANTED_HARMONIZE.0);

    /// The same options, collecting evidence rather than paying the mana cost.
    #[must_use]
    pub const fn with_evidence_instead(self) -> Castings {
        assert!(
            self.0 & Castings::UNLISTED == 0,
            "one way that no face lists at most"
        );
        Castings(self.0 | Castings::EVIDENCE_INSTEAD.0)
    }

    /// Whether it is that cast ([`Castings::EVIDENCE_INSTEAD`]).
    pub const fn collects_evidence_instead(self) -> bool {
        self.0 & Castings::UNLISTED == Castings::EVIDENCE_INSTEAD.0
    }

    /// The same options, cast for the cost a rule change gives that is numbered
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
        let code = match number {
            0 => Castings::KEYED,
            1 => Castings::WARP,
            2 => Castings::COST,
            _ => Castings::COST_FROM,
        };
        assert!(
            number == 0 || number == 2 || !self.retraces(),
            "not cast from a graveyard"
        );
        Castings(self.0 | code)
    }

    /// The number of the cost a rule change gives that the cast pays
    /// ([`Castings::with_keyed`]).
    pub const fn granted_keyed(self) -> Option<u8> {
        if self.0 & Castings::KEYED == Castings::KEYED {
            Some(if self.0 & Castings::COST == Castings::COST {
                2
            } else {
                0
            })
        } else if self.pays_granted_warp() {
            Some(1)
        } else if self.0 & Castings::UNLISTED == Castings::COST_FROM {
            Some(3)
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
    fn a_cost_no_keyword_names_is_told_from_the_other_granted_casts() {
        let cost = |keyword| KeyedGrant {
            keyword,
            cost: mana("{W}{U}{B}{R}{G}"),
        };
        let anywhere = cost(GrantedKeyword::Cost);
        let from_exile = cost(GrantedKeyword::CostFrom(crate::Zone::Exile));
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(anywhere) && grants.add(from_exile));
        assert!(!grants.add(cost(GrantedKeyword::CostFrom(crate::Zone::Hand))));
        assert_eq!(
            grants.iter().collect::<Vec<_>>(),
            [(2, anywhere), (3, from_exile)]
        );
        for (costs, number, retraces) in [
            (Castings::only(1).with_keyed(2), 2, false),
            (Castings::only(1).with_retrace().with_keyed(2), 2, true),
            (Castings::only(1).with_keyed(3), 3, false),
        ] {
            assert_eq!(costs.granted_keyed(), Some(number));
            assert_eq!(costs.retraces(), retraces);
            assert!(!costs.is_free() && !costs.escapes() && !costs.pays_granted_warp());
            assert!(!costs.has_granted_mayhem() && !costs.has_granted_harmonize());
            assert!(!costs.discards_instead() && costs.graveyard_way().is_none());
            assert_eq!(costs.indices().count(), 1);
            assert!(
                (costs.paid(&Face::EMPTY, &grants))
                    .any(|paid| paid == CastingOption::alternative(anywhere.cost, &[]))
            );
            // "If its alternative cost was paid" is about the cost the face prints.
            assert!(!(costs.kinds(&Face::EMPTY, &grants)).contains(CastingKind::Alternative));
        }
        assert_eq!(Castings::NONE.with_keyed(0).granted_keyed(), Some(0));
        assert_eq!(Castings::NONE.with_keyed(1).granted_keyed(), Some(1));
        assert_eq!(
            Castings::GRANTED_RETRACE.with_keyed(0).granted_keyed(),
            Some(0)
        );
    }

    #[test]
    fn a_cast_for_evidence_is_told_from_the_other_granted_casts() {
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add_evidence(10) && grants.add_evidence(10));
        assert!(!grants.add_evidence(8), "no room for a second amount");
        let costs = Castings::only(1).with_evidence_instead();
        assert!(costs.collects_evidence_instead());
        assert!(!costs.is_free() && !costs.escapes() && !costs.retraces());
        assert!(!costs.has_granted_mayhem() && !costs.has_granted_harmonize());
        assert!(!costs.discards_instead() && !costs.pays_granted_warp());
        assert!(costs.granted_keyed().is_none() && costs.graveyard_way().is_none());
        assert_eq!(costs.indices().count(), 1);
        let paid: Vec<_> = costs.paid(&Face::EMPTY, &grants).collect();
        let parts = Cost::collect_evidence(10).parts();
        assert_eq!(paid, [CastingOption::alternative(ManaCost::NONE, parts)]);
        let kinds = costs.kinds(&Face::EMPTY, &grants);
        // "If its alternative cost was paid" and "if evidence was collected" are about costs that
        // the face prints.
        assert!(!kinds.contains(CastingKind::Alternative));
        assert!(!kinds.contains(CastingKind::Evidence));
        for costs in [
            Castings::NONE,
            Castings::FREE,
            Castings::ESCAPE,
            Castings::GRANTED_RETRACE,
            Castings::GRANTED_MAYHEM,
            Castings::GRANTED_HARMONIZE,
            Castings::DISCARD_INSTEAD,
            Castings::NONE.with_keyed(0),
            Castings::NONE.with_keyed(1),
            Castings::NONE.with_keyed(2),
            Castings::NONE.with_keyed(3),
            Castings::GRANTED_RETRACE.with_keyed(0),
            Castings::GRANTED_RETRACE.with_keyed(2),
            Castings::NONE.with_graveyard_way(0),
            Castings::NONE.with_graveyard_way(1),
        ] {
            assert!(!costs.collects_evidence_instead());
        }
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
