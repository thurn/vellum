//! The number of creatures in a player's party.
//!
//! Implements: CR 700.8

use vellum_card::{Subtype, Types};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The four creature types of a party. The type at index `i` is bit `i` of a creature's
/// [`party_roles`].
const PARTY: [Subtype; 4] = [
    Subtype::Cleric,
    Subtype::Rogue,
    Subtype::Warrior,
    Subtype::Wizard,
];

/// The party types a creature has, one bit each, where `has` answers whether it has a type.
pub fn party_roles(has: &dyn Fn(Subtype) -> bool) -> u8 {
    (PARTY.iter().zip(0..))
        .filter(|&(&subtype, _)| has(subtype))
        .fold(0, |roles, (_, bit)| roles | 1 << bit)
}

/// The number of creatures in the party of a player who controls `creatures`, each entry the
/// [`party_roles`] of a creature and how many of that creature there are, since one permanent of
/// a `Large` game may stand for many tokens (see [CR 700.8]): "A player's party consists of up
/// to one Cleric creature that player controls, up to one Rogue creature they control, up to
/// one Warrior creature they control, and up to one Wizard creature they control." A creature
/// with several of those types fills one place, in the way that gives the largest party
/// ([CR 700.8b]): "If there are different ways to count such a creature that results in
/// different numbers of creatures in a player's party, it is counted in such a way to get the
/// highest result."
///
/// The largest party is the largest matching of the four types to distinct creatures, which
/// is four less the largest deficiency over the sets of types (Hall's theorem): for a set of
/// types, how many more types it has than creatures with any of them. Sixteen sets, counted
/// without allocating.
///
/// [CR 700.8]: https://yawgatog.com/resources/magic-rules/#R7008
/// [CR 700.8b]: https://yawgatog.com/resources/magic-rules/#R7008b
#[cold]
#[inline(never)]
pub fn party_among(creatures: &mut dyn Iterator<Item = (u8, u64)>) -> u8 {
    // For each set of types, the creatures with any type of it, saturating at 4: a set never
    // has more than four types, so more creatures than that never change the deficiency.
    let mut covered = [0u8; 16];
    for (roles, count) in creatures {
        let count = u8::try_from(count.min(4)).unwrap_or(4);
        for (set, n) in (0u8..).zip(&mut covered) {
            if set & roles != 0 {
                *n = (*n + count).min(4);
            }
        }
    }
    let deficiency = (0u8..)
        .zip(covered)
        .map(|(set, n)| {
            u8::try_from(set.count_ones())
                .unwrap_or(4)
                .saturating_sub(n)
        })
        .max()
        .unwrap_or(0);
    4 - deficiency
}

impl<L: Layout> State<L> {
    /// The number of creatures in `player`'s party ([`party_among`]), by the permanents' layer
    /// results as they stand. The layers count from their own rows instead, as they apply.
    #[cold]
    #[inline(never)]
    pub fn party_size(&self, t: &GameTable, player: Seat) -> u8 {
        party_among(&mut self.party_creatures(t, player))
    }

    /// The party types of which one more creature, with no other of the four, would make
    /// `player`'s party larger than `size`, its size now, in [`PARTY`]'s order. A creature with
    /// two of the types fills one place, so with a lone Cleric Wizard another of either adds one.
    pub fn party_openings(
        &self,
        t: &GameTable,
        player: Seat,
        size: u8,
    ) -> impl Iterator<Item = Subtype> {
        (PARTY.into_iter().zip(0..)).filter_map(move |(subtype, bit)| {
            let mut joined = self.party_creatures(t, player).chain([(1 << bit, 1)]);
            (party_among(&mut joined) > size).then_some(subtype)
        })
    }

    /// The [`party_roles`] of each creature `player` controls, and how many of it there are.
    fn party_creatures(&self, t: &GameTable, player: Seat) -> impl Iterator<Item = (u8, u64)> {
        (self.battlefield().iter())
            .filter(move |&&slot| {
                self.controller(slot) == player && self.types(t, slot).contains(Types::CREATURE)
            })
            .map(|&slot| {
                let roles = party_roles(&|subtype| self.has_subtype(t, slot, subtype));
                (roles, self.multiplicity(slot))
            })
    }
}
