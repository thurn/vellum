//! [`KeyedGrants`]: the keyword costs a game's rule changes give spells, and how a
//! [`Castings`] names the one a cast pays.

use crate::mana::ManaCost;

use super::{Castings, CostKeyword};

/// A keyword and its cost that a rule change gives some spells
/// ([`crate::Governed::KeyedCost`]), as "web-slinging {G}{W}{U}".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyedGrant {
    pub keyword: CostKeyword,
    pub cost: ManaCost,
}

/// The distinct [`KeyedGrant`]s of a game's cards, numbered from 0 in the order the cards
/// name them. A game's card table finds them once, so a cast says which it pays by its number
/// alone and its cost is read without the rule change, which may end before it is paid: the
/// permanent that makes it may be the creature returned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyedGrants([Option<KeyedGrant>; KeyedGrants::MOST]);

impl KeyedGrants {
    /// The most a game has: a [`Castings`] has one code for them, so a card that gives a second
    /// different one needs a wider [`Castings`].
    pub const MOST: usize = 1;
    pub const NONE: KeyedGrants = KeyedGrants([None; KeyedGrants::MOST]);

    /// Adds `grant` unless it is there already; whether there was room for it.
    #[must_use]
    pub fn add(&mut self, grant: KeyedGrant) -> bool {
        for place in &mut self.0 {
            match place {
                Some(held) if *held == grant => return true,
                Some(_) => {}
                None => {
                    *place = Some(grant);
                    return true;
                }
            }
        }
        false
    }

    /// The grant numbered `number`.
    pub fn get(&self, number: u8) -> Option<KeyedGrant> {
        self.0.get(usize::from(number)).copied().flatten()
    }

    /// Each grant with its number.
    pub fn iter(&self) -> impl Iterator<Item = (u8, KeyedGrant)> + '_ {
        (0..).zip(self.0.iter().map_while(|&grant| grant))
    }
}

impl Castings {
    /// The bits of a cast for a keyword cost a rule change gives: those of [`Castings::FREE`]
    /// and [`Castings::GRANTED_MAYHEM`], which are alternative costs, so no cast pays both of
    /// them (see CR 118.9a). Retrace is an additional cost, so the bits of
    /// [`Castings::GRANTED_RETRACE`] may be set with these.
    const KEYED: u8 = Castings::FREE.0 | Castings::GRANTED_MAYHEM.0;

    /// The same options, cast for the keyword cost a rule change gives that is numbered
    /// `number` among the game's ([`KeyedGrants`]).
    #[must_use]
    pub const fn with_keyed(self, number: u8) -> Castings {
        assert!(
            (number as usize) < KeyedGrants::MOST,
            "one granted keyword cost at most"
        );
        assert!(
            !self.is_free()
                && !self.escapes()
                && !self.has_granted_mayhem()
                && !self.has_granted_harmonize()
                && self.granted_keyed().is_none(),
            "one alternative cost at most"
        );
        Castings(self.0 | Castings::KEYED)
    }

    /// The number of the keyword cost a rule change gives that the cast pays
    /// ([`Castings::with_keyed`]).
    pub const fn granted_keyed(self) -> Option<u8> {
        if self.0 & Castings::KEYED == Castings::KEYED {
            Some(0)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CastingKind, CastingOption, Face, mana};

    fn grant(cost: &'static str) -> KeyedGrant {
        KeyedGrant {
            keyword: CostKeyword::WebSlinging,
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
