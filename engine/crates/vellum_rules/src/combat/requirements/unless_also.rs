//! "This creature can't attack unless a black or green creature also attacks."
//! ([`vellum_card::Governed::UnlessAlso`]): a restriction broken when no other creature of that kind
//! is in the declaration (see [CR 508.1c], see [CR 509.1b]).
//!
//! Each different thing that some creature needs beside it is a *kind*, numbered by its place among
//! those of the battlefield, and a creature is a set of the kinds it needs and of those it is
//! ([`Also`]). A declaration then keeps which kinds it has one of and which it has two of
//! ([`Partners`]): one that a creature needs and is itself takes two.
//!
//! The most requirements that attackers obey (see CR 508.1d) are found by trying which creature is
//! the first of each kind ([`best_with_partners`]).
//!
//! In a game with no card that says it, [`Also::of`] is one test of each rule about attacking alone.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//!
//! Implements: none. Reads a restriction of the declarations (CR 508.1, CR 509.1).

use super::attack_scores::{Chosen, OptionalPick, best_of_powers};
use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::{Partner, partners_needed, partners_possible};
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The kinds of creature that one needs beside it and those that it is, a bit for each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::combat) struct Also {
    needs: u64,
    is: u64,
}

/// The kinds that a declaration has and needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::combat) struct Partners {
    /// The kinds it has a creature of.
    one: u64,
    /// The kinds it has two creatures of or more.
    two: u64,
    /// The kinds that a creature which is not one needs.
    needs_one: u64,
    /// The kinds that a creature which is one itself needs, so that it takes another.
    needs_two: u64,
}

impl Also {
    /// Those of the creature in `slot` as an attacker, or with `attacks` false as a blocker.
    #[inline]
    pub(in crate::combat) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        attacks: bool,
    ) -> Also {
        if partners_possible(t) {
            Also::in_force(s, t, slot, attacks)
        } else {
            Also::default()
        }
    }

    #[cold]
    #[inline(never)]
    fn in_force<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, attacks: bool) -> Also {
        let mut kinds: Vec<Partner> = Vec::new();
        for &creature in s.battlefield() {
            for partner in partners_needed(s, t, creature, attacks) {
                if !kinds.contains(&partner) {
                    kinds.push(partner);
                }
            }
        }
        let own = partners_needed(s, t, slot, attacks);
        let mut also = Also::default();
        for (at, partner) in kinds.iter().enumerate() {
            // A game has room for 64 rule changes, and a text change makes at most one kind more of a
            // rule: a board with more kinds than bits is none that a game reaches.
            let bit = 1 << at.min(63);
            if own.contains(partner) {
                also.needs |= bit;
            }
            if partner.is(s, t, slot) {
                also.is |= bit;
            }
        }
        also
    }

    /// Whether it needs another creature beside it.
    pub(in crate::combat) fn needs_any(self) -> bool {
        self.needs != 0
    }

    /// Whether it is of the first kind that `partners` lack, if they lack one.
    pub(in crate::combat) fn helps(self, partners: Partners) -> bool {
        let unmet = partners.lacks();
        unmet == 0 || self.is & (1 << unmet.trailing_zeros()) != 0
    }

    /// How many creatures like it `partners` have use for: two of a kind that they have none of, and
    /// one of a kind that they have one of.
    pub(super) fn useful(self, partners: Partners) -> u16 {
        if self.is & !partners.one != 0 {
            2
        } else {
            u16::from(self.is & !partners.two != 0)
        }
    }
}

impl Partners {
    /// The same with `count` creatures more, each of them `also`.
    pub(in crate::combat) fn with(self, also: Also, count: u64) -> Partners {
        if count == 0 {
            return self;
        }
        let more = if count > 1 { also.is } else { 0 };
        Partners {
            one: self.one | also.is,
            two: self.two | (self.one & also.is) | more,
            needs_one: self.needs_one | (also.needs & !also.is),
            needs_two: self.needs_two | (also.needs & also.is),
        }
    }

    fn lacks(self) -> u64 {
        (self.needs_one & !self.one) | (self.needs_two & !self.two)
    }

    /// Whether some creature lacks another that it needs beside it.
    pub(in crate::combat) fn unmet(self) -> bool {
        self.lacks() != 0
    }

    /// The kinds that its creatures or those of `optional` need.
    pub(super) fn wanted(self, optional: &[OptionalPick]) -> u64 {
        (optional.iter()).fold(self.needs_one | self.needs_two, |all, pick| {
            all | pick.also.needs
        })
    }
}

/// Whether some creature of `declared` lacks another that it can't attack without, or with `attacks`
/// false can't block without.
#[inline]
pub(super) fn unmet<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    declared: Bitboard<L::Slot>,
    attacks: bool,
) -> bool {
    partners_possible(t)
        && (s.battlefield().iter().copied())
            .filter(|&slot| declared.contains(slot))
            .fold(Partners::default(), |partners, slot| {
                partners.with(Also::of(s, t, slot, attacks), s.multiplicity(slot))
            })
            .unmet()
}

/// Whether the creature in `slot` has each creature that it can't attack without among those that
/// `company` accepts.
pub(in crate::combat) fn has_partners<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    company: &dyn Fn(L::Slot) -> bool,
) -> bool {
    let own = Partners::default().with(Also::of(s, t, slot, true), 1);
    let beside = (s.battlefield().iter()).filter(|&&other| company(other));
    !beside
        .fold(own, |partners, &other| {
            let is = Also {
                needs: 0,
                ..Also::of(s, t, other, true)
            };
            partners.with(is, s.multiplicity(other) - u64::from(other == slot))
        })
        .unmet()
}

/// [`super::best_of`] where the creatures need the kinds of `wanted`. For the first of them, either
/// no creature that lacks one attacks, or some creature is the first of the kind.
#[cold]
#[inline(never)]
pub(super) fn best_with_partners(
    limit: usize,
    chosen: Chosen,
    optional: &[OptionalPick],
    wanted: u64,
) -> Option<u32> {
    if chosen.count > limit {
        return None;
    }
    if wanted == 0 {
        return best_of_powers(limit, chosen, optional);
    }
    let kind = 1 << wanted.trailing_zeros();
    let has_one = chosen.partners.one & kind != 0;
    let mut best = None;
    if chosen.partners.lacks() & kind == 0 {
        let kept: Vec<OptionalPick> = (optional.iter().copied())
            .filter(|pick| has_one || pick.also.needs & kind == 0)
            .collect();
        best = best_with_partners(limit, chosen, &kept, wanted & !kind);
        if has_one {
            return best;
        }
    }
    if chosen.count == limit {
        return best;
    }
    // Of creatures alike in every way that counts, one is tried.
    let mut tried: Vec<OptionalPick> = Vec::new();
    for (at, &pick) in optional.iter().enumerate() {
        if pick.also.is & kind == 0 || tried.contains(&pick) {
            continue;
        }
        tried.push(pick);
        let mut others = optional.to_vec();
        others.remove(at);
        best = best.max(best_with_partners(
            limit,
            chosen.with(pick),
            &others,
            wanted,
        ));
    }
    best
}
