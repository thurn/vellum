//! [`Castings`] methods for granted keyword costs and added graveyard permissions.

use super::{Castings, GrantedKeyword, KeyedGrant, KeyedGrants};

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
                && !self.has_granted_emerge()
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
            Castings::retraces_with(number) || !self.retraces(),
            "no code for that cost with a granted retrace"
        );
        Castings(self.0 | code, self.1)
    }

    /// Whether a cast for the cost numbered `number` ([`Castings::with_keyed`]) may be a granted
    /// retrace too. There is no code for the other two numbers with one, so such a cast is not
    /// offered where a game's cards give a third cost that can be paid from a graveyard.
    pub const fn retraces_with(number: u8) -> bool {
        number == 0 || number == 2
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
        } else if self.0 & Castings::UNLISTED == Castings::WARP {
            Some(1)
        } else if self.0 & Castings::UNLISTED == Castings::COST_FROM {
            Some(3)
        } else {
            None
        }
    }

    /// The same options, cast from a graveyard, the top of a library or exile for what a permission
    /// asks beside the other costs, paid the way numbered `way` ([`KeyedGrants::added`]). The number
    /// has a byte of its own, so the cost is paid with any alternative cost another effect gives
    /// the spell (see CR 118.9d).
    #[must_use]
    pub const fn with_added_way(self, way: u8) -> Castings {
        assert!(self.1 == 0, "a spell is cast under one permission");
        assert!(
            (way as usize) < KeyedGrants::MOST_ADDED,
            "no such added way"
        );
        Castings(self.0, way + 1)
    }

    /// The number of the way a cast pays what a permission asks beside its other costs
    /// ([`Castings::with_added_way`]).
    pub const fn added_way(self) -> Option<u8> {
        self.1.checked_sub(1)
    }

    /// Whether the cast pays the warp cost a rule change gives ([`crate::Governed::GrantWarp`]),
    /// one of `grants`, the game's.
    #[inline]
    pub fn pays_granted_warp(self, grants: &KeyedGrants) -> bool {
        self.granted_keyed()
            .and_then(|number| grants.get(number))
            .is_some_and(|grant| grant.keyword == GrantedKeyword::Warp)
    }

    /// Whether the cast pays the blitz cost a rule change gives
    /// ([`crate::Governed::GrantBlitzAtManaCost`]), one of `grants`, the game's.
    #[inline]
    pub fn pays_granted_blitz(self, grants: &KeyedGrants) -> bool {
        self.granted_keyed()
            .and_then(|number| grants.get(number))
            .is_some_and(KeyedGrant::is_blitz)
    }

    /// Whether the cast pays the jump-start an effect grants ([`crate::Modification::GrantJumpStart`]),
    /// one of `grants`, the game's.
    #[inline]
    pub fn pays_granted_escape_for(self, grants: &KeyedGrants) -> bool {
        self.granted_keyed()
            .and_then(|number| grants.get(number))
            .is_some_and(|grant| grant.kind() == Some(super::CastingKind::Escape))
    }

    /// Whether the cast pays a flashback cost with colored mana that an effect gives the card
    /// ([`crate::FlashbackCost::Mana`]), one of `grants`, the game's.
    #[inline]
    pub fn pays_granted_flashback(self, grants: &KeyedGrants) -> bool {
        self.granted_keyed()
            .and_then(|number| grants.get(number))
            .is_some_and(|grant| grant.keyword == GrantedKeyword::Flashback)
    }

    /// Whether it pays the jump-start an effect grants.
    pub fn pays_granted_jump_start(self, grants: &KeyedGrants) -> bool {
        self.granted_keyed()
            .and_then(|number| grants.get(number))
            .is_some_and(|grant| grant == KeyedGrant::JUMP_START)
    }

    /// Whether the cast pays the beam me up an effect grants
    /// ([`crate::Modification::GrantBeamMeUp`]), one of `grants`, the game's.
    #[inline]
    pub fn pays_granted_beam_me_up(self, grants: &KeyedGrants) -> bool {
        self.granted_keyed()
            .and_then(|number| grants.get(number))
            .is_some_and(|grant| matches!(grant.keyword, GrantedKeyword::BeamMeUp { .. }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AddedBy, AddedGrant, CastingKind, CastingKinds, CastingOption, Cost, CostKeyword, CostPart,
        CounterKind, Face, Filter, ManaCost, mana,
    };

    fn grant(cost: &'static str) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::Keyed(CostKeyword::WebSlinging),
            cost: mana(cost),
            parts: &[],
        }
    }

    /// A face whose options leave none that a cast here pays past its list.
    static LISTS_TWO: Face = Face::EMPTY.casting(&[CastingOption::Gift, CastingOption::Bargain]);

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
        assert!(!costs.is_free() && !costs.escapes() && !costs.has_granted_mayhem());
        assert!(!costs.retraces());
        assert_eq!(costs.indices().count(), 1);
        assert!(!costs.has_granted_harmonize());

        let warp = |cost| KeyedGrant {
            keyword: GrantedKeyword::Warp,
            cost: mana(cost),
            parts: &[],
        };
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(warp("{2}{R}")));
        assert_eq!(grants.iter().collect::<Vec<_>>(), [(1, warp("{2}{R}"))]);
        assert!(grants.add(grant("{G}{W}{U}")), "a place of its own");
        assert!(costs.pays_granted_warp(&grants));
        for costs in [
            Castings::NONE.with_keyed(0),
            Castings::GRANTED_HARMONIZE,
            Castings::GRANTED_RETRACE.with_keyed(0),
        ] {
            assert!(!costs.pays_granted_warp(&grants));
        }
        assert!(grants.add(warp("{B}")), "a second takes a free number");
        assert!(Castings::NONE.with_keyed(3).pays_granted_warp(&grants));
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
    fn a_cast_for_evidence_pays_it_and_no_mana() {
        let evidence = |n| KeyedGrant {
            keyword: GrantedKeyword::Evidence(n),
            cost: ManaCost::NONE,
            parts: &[],
        };
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(evidence(10)) && grants.add(evidence(10)));
        let costs = Castings::only(1).with_keyed(3);
        let paid: Vec<_> = costs.paid(&LISTS_TWO, &grants).collect();
        let parts = Cost::collect_evidence(10).parts();
        assert_eq!(
            paid,
            [
                CastingOption::Bargain,
                CastingOption::alternative(ManaCost::NONE, parts)
            ]
        );
        // "If its alternative cost was paid" and "if evidence was collected" are about costs that
        // the face prints.
        assert_eq!(
            costs.kinds(&LISTS_TWO, &grants),
            CastingKinds::NONE.with(CastingKind::Bargain)
        );
    }

    #[test]
    fn a_cost_no_keyword_names_is_told_from_the_other_granted_casts() {
        let cost = |keyword| KeyedGrant {
            keyword,
            cost: mana("{W}{U}{B}{R}{G}"),
            parts: &[],
        };
        let anywhere = cost(GrantedKeyword::Cost);
        let from_exile = cost(GrantedKeyword::CostFrom(crate::Zone::Exile));
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(anywhere) && grants.add(from_exile));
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
            assert!(!costs.is_free() && !costs.escapes() && !costs.pays_granted_warp(&grants));
            assert!(!costs.has_granted_mayhem() && !costs.has_granted_harmonize());
            assert!(!costs.discards_instead() && costs.added_way().is_none());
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
    fn a_cast_from_a_graveyard_pays_one_way_to_forage() {
        let mut grants = KeyedGrants::NONE;
        let forage = AddedGrant {
            by: AddedBy::GraveyardRule,
            exiled_instead: false,
            spells: Filter::Any,
            parts: &[CostPart::FORAGE],
            enters_with: Some(CounterKind::Finality),
        };
        assert!(grants.add_beside(forage) && grants.add_beside(forage));
        assert_eq!(forage.ways().collect::<Vec<_>>(), [0, 1]);
        for (way, cost) in [(0, Cost::FORAGE_EXILE), (1, Cost::FORAGE_SACRIFICE)] {
            let costs = Castings::only(1).with_added_way(way);
            assert_eq!(costs.added_way(), Some(way));
            assert!(!costs.is_free() && !costs.escapes() && !costs.retraces());
            assert!(!costs.has_granted_mayhem() && !costs.has_granted_harmonize());
            assert!(!costs.discards_instead() && costs.granted_keyed().is_none());
            let paid: Vec<_> = costs.paid(&LISTS_TWO, &grants).collect();
            assert_eq!(
                paid,
                [
                    CastingOption::Bargain,
                    CastingOption::FromGraveyard {
                        only_if: None,
                        parts: cost.parts(),
                        enters_with: Some(CounterKind::Finality),
                    }
                ]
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
            assert_eq!(costs.added_way(), None);
        }
    }

    /// Maestros Ascendancy's cost and Falco Spara's have a way each, told apart by its number, and
    /// a third cost beside them has one of its own too.
    #[test]
    fn two_added_costs_with_one_way_each_have_numbers_of_their_own() {
        const SACRIFICE: &[CostPart] = &[CostPart::sacrifice(Filter::Any)];
        const COUNTER: &[CostPart] = &[CostPart::remove_any_counter_from(Filter::Any)];
        let grant = |by, parts| AddedGrant {
            by,
            spells: Filter::Any,
            parts,
            enters_with: None,
            exiled_instead: false,
        };
        let graveyard = grant(AddedBy::EachTurn, SACRIFICE);
        let library = grant(AddedBy::LibraryTop, COUNTER);
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add_beside(graveyard) && grants.add_beside(library));
        assert!(grants.add_beside(grant(AddedBy::GraveyardRule, COUNTER)));
        let paid = |way| -> Vec<_> {
            (Castings::NONE
                .with_added_way(way)
                .paid(&Face::EMPTY, &grants))
            .collect()
        };
        assert_eq!(paid(0), [graveyard.option(0).expect("its one way")]);
        assert_eq!(
            paid(1),
            [CastingOption::Additional {
                cost: ManaCost::NONE,
                parts: COUNTER,
            }]
        );
    }

    #[test]
    fn a_cast_pays_the_grant_it_numbers() {
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(grant("{G}{W}{U}")));
        assert!(grants.add(grant("{G}{W}{U}")), "the same grant again");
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

    /// Primal Prayers' and Leyline of Mutation's costs, which no keyword names, are each told
    /// apart, and each may be paid with a granted retrace.
    #[test]
    fn different_costs_of_one_sort_have_numbers_of_their_own() {
        const ENERGY: &[CostPart] = &[CostPart::PayCounters(CounterKind::Energy, 1)];
        let cost = |mana_cost| KeyedGrant {
            keyword: GrantedKeyword::Cost,
            cost: mana(mana_cost),
            parts: &[],
        };
        let energy = KeyedGrant {
            parts: ENERGY,
            ..cost("{0}")
        };
        let all = [cost("{W}{U}{B}{R}{G}"), energy, cost("{0}"), cost("{2}")];
        let mut grants = KeyedGrants::NONE;
        for grant in all {
            assert!(grants.add(grant) && grants.add(grant));
        }
        assert!(!grants.add(cost("{3}")), "no number is left");
        assert!(grants.add(all[3]), "one it has already");
        for (grant, retraces) in all.into_iter().zip([true, true, false, false]) {
            let (number, _) = (grants.iter())
                .find(|&(_, given)| given == grant)
                .expect("a number of its own");
            assert_eq!(Castings::retraces_with(number), retraces);
            let costs = Castings::only(1).with_keyed(number);
            let paid: Vec<_> = costs.paid(&LISTS_TWO, &grants).collect();
            assert_eq!(paid, [CastingOption::Bargain, grant.option(LISTS_TWO.cost)]);
        }
    }

    /// What a permission asks is an additional cost, so it is paid after any alternative cost that
    /// another effect gives the spell, and changes nothing about which one that is.
    #[test]
    fn an_added_cost_is_paid_with_each_alternative_cost_an_effect_gives() {
        const COUNTER: &[CostPart] = &[CostPart::remove_any_counter_from(Filter::Any)];
        let library = AddedGrant {
            by: AddedBy::LibraryTop,
            spells: Filter::Any,
            parts: COUNTER,
            enters_with: None,
            exiled_instead: false,
        };
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add_beside(library));
        assert!(grants.add(KeyedGrant {
            keyword: GrantedKeyword::Cost,
            cost: mana("{W}{U}{B}{R}{G}"),
            parts: &[],
        }));
        let listed = Castings::only(1);
        for costs in [
            listed.with_free(),
            listed.with_keyed(2),
            listed.with_emerge(),
        ] {
            let both = costs.with_added_way(0);
            assert_eq!(both.added_way(), Some(0));
            assert_eq!(both.is_free(), costs.is_free());
            assert_eq!(both.granted_keyed(), costs.granted_keyed());
            assert_eq!(both.has_granted_emerge(), costs.has_granted_emerge());
            assert!(!both.is_free_alone());
            let paid: Vec<_> = both.paid(&LISTS_TWO, &grants).collect();
            let expected: Vec<_> = costs
                .paid(&LISTS_TWO, &grants)
                .chain(library.option(0))
                .collect();
            assert_eq!(paid, expected);
        }
    }

    /// A cast has room to number so many ways, and forage takes two of them.
    #[test]
    fn a_grant_with_no_room_for_all_its_ways_is_refused() {
        // Grants that differ in how many of these parts they have.
        const LIFE: &[CostPart] = &[CostPart::Life(1); KeyedGrants::MOST_ADDED + 1];
        let grant = |parts| AddedGrant {
            by: AddedBy::GraveyardRule,
            exiled_instead: false,
            spells: Filter::Any,
            parts,
            enters_with: None,
        };
        let mut grants = KeyedGrants::NONE;
        for parts in 1..KeyedGrants::MOST_ADDED {
            assert!(grants.add_beside(grant(&LIFE[..parts])));
        }
        assert!(!grants.add_beside(grant(&[CostPart::FORAGE])));
        assert!(grants.add_beside(grant(&LIFE[..KeyedGrants::MOST_ADDED])));
        assert!(!grants.add_beside(grant(LIFE)));
        let last = u8::try_from(KeyedGrants::MOST_ADDED - 1).expect("a few ways");
        assert!(grants.added_at(last).is_some() && grants.added_at(last + 1).is_none());
    }
}
