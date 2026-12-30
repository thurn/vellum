//! The mana that replacement effects have a tap make in place of its own, and whether the order they
//! apply in changes it.
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.12.

use super::{Product, Replacement, outcomes};
use crate::mana::KINDS;

/// What a replacement has a tap make in place of its own mana: `amount` mana of one of `colors`.
/// The player who taps the permanent chooses the one among several ([`super::MatchingChanges::choose`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::mana) struct Instead {
    pub(in crate::mana) colors: u8,
    pub(in crate::mana) amount: u64,
}

impl Instead {
    /// It as a term of an activation: its kinds, its amount, and whether that is all of one kind that
    /// is still to be chosen.
    pub(in crate::mana) fn term(self) -> (u8, u64, bool) {
        let chosen = self.amount > 1 && !self.colors.is_power_of_two();
        (self.colors, self.amount, chosen)
    }
}

impl Product {
    /// This product for each kind that its player may choose for it.
    pub(in crate::mana) fn each_kind(self) -> impl Iterator<Item = Product> {
        let kinds = self.mana.map_or(1, |mana| mana.colors);
        (0..KINDS)
            .map(|k| 1u8 << k)
            .filter(move |kind| kinds & kind != 0)
            .map(move |colors| Product {
                mana: self.mana.map(|mana| Instead { colors, ..mana }),
                ..self
            })
    }

    /// The same product written one way, for comparing what orders of replacements make: two
    /// times one {C} is two {C}.
    fn plain(self) -> Product {
        match self.mana {
            Some(mana) => Product {
                mana: Some(Instead {
                    amount: mana.amount.saturating_mul(self.multiplier),
                    ..mana
                }),
                multiplier: 1,
            },
            None => self,
        }
    }
}

/// Whether each order of applying `unused` makes the same mana, of an ability that makes `amount`,
/// where any of `candidates`, each its place in `unused` and the product after it, may be first:
/// then its player has nothing to choose.
pub(super) fn makes_the_same<S>(
    amount: u64,
    candidates: &[(usize, Product)],
    unused: &[(Option<S>, Replacement)],
) -> bool {
    let mut made: Option<Product> = None;
    (candidates.iter()).all(|&(first, product)| {
        let remaining = (unused.iter().enumerate())
            .filter_map(|(i, &(_, effect))| (i != first).then_some(effect));
        (outcomes(amount, product, remaining).into_iter())
            .all(|way| *made.get_or_insert(way.plain()) == way.plain())
    })
}
