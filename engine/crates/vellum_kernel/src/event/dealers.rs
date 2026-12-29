//! Which tokens of a stack dealt some damage, and how much each of them did.
//!
//! Implements: none. Defines the record a damage event keeps of its source's stack.

use crate::layout::{Layout, Small};
use crate::stacks::TokenMultiplicity as _;

/// The tokens of a stack that dealt the damage of one event to one recipient. Each token is a
/// source of its own, and an ability of one token has that token alone deal its damage, so the
/// size of the stack does not say how many dealt it.
///
/// The tokens of the stack are counted from 0. Those from [`Dealers::first`] on dealt the damage,
/// each as much as the others but for the last, which dealt what was left where an effect
/// prevented or redirected part of the damage: 5 damage of three 2/2 tokens is 2, 2 and 1.
///
/// Every other source is [`Dealers::ONE`], and so is one token of a stack. [`Small`] holds no
/// stacks, so there this takes no space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dealers<L: Layout = Small> {
    /// The place of the first of them, plus 1, since a multiplicity is never 0.
    place: L::Multiplicity,
    tokens: L::Multiplicity,
    /// What each of them dealt, but for the last, or 1 where there is only one of them.
    each: L::Multiplicity,
}

impl<L: Layout> Dealers<L> {
    /// One source that dealt all of the damage.
    pub const ONE: Self = Self {
        place: L::Multiplicity::ONE,
        tokens: L::Multiplicity::ONE,
        each: L::Multiplicity::ONE,
    };

    /// `tokens` tokens of a stack that dealt `each` damage each.
    #[inline]
    #[must_use]
    pub fn of(tokens: u64, each: u64) -> Self {
        if !L::Multiplicity::SUPPORTED || tokens <= 1 {
            return Self::ONE;
        }
        let count = |n: u64| L::Multiplicity::of(n.max(1)).unwrap_or_default();
        Self {
            place: L::Multiplicity::ONE,
            tokens: count(tokens),
            each: count(each),
        }
    }

    /// The tokens from the place `first` on that it takes to deal `amount` damage, `each` apiece.
    #[must_use]
    pub fn dividing(amount: u64, each: u64, first: u64) -> Self {
        let each = each.max(1);
        Self {
            place: L::Multiplicity::of(first.saturating_add(1)).unwrap_or_default(),
            ..Self::of(amount.div_ceil(each), each)
        }
    }

    /// How many tokens dealt the damage, or 1 for any other source.
    #[inline]
    pub fn tokens(self) -> u64 {
        self.tokens.get()
    }

    /// The place in the stack of the first of them, counted from 0.
    #[inline]
    pub fn first(self) -> u64 {
        self.place.get() - 1
    }

    /// What each of them dealt of `amount`, but for the last.
    #[inline]
    pub fn each(self, amount: u64) -> u64 {
        if self.tokens() > 1 {
            self.each.get()
        } else {
            amount
        }
    }

    /// What the last of them dealt of `amount`. An amount too large to count is cut, and then it
    /// is as much as the others.
    fn last(self, amount: u64) -> u64 {
        let each = self.each(amount);
        amount
            .checked_sub(each.saturating_mul(self.tokens() - 1))
            .filter(|&rest| rest > 0)
            .map_or(each, |rest| rest.min(each))
    }

    /// What the token at `place` of the stack dealt of `amount`, 0 if it is not one of them.
    pub fn share(self, amount: u64, place: u64) -> u64 {
        match place.checked_sub(self.first()) {
            Some(at) if at + 1 < self.tokens() => self.each(amount),
            Some(at) if at + 1 == self.tokens() => self.last(amount),
            Some(_) | None => 0,
        }
    }

    /// Where the last of them dealt less of `amount` than the others: the others and what they
    /// dealt in all, and the last one and what it dealt.
    #[inline]
    pub fn last_apart(self, amount: u64) -> Option<[(Self, u64); 2]> {
        if !L::Multiplicity::SUPPORTED || self.tokens() <= 1 {
            return None;
        }
        let (each, last) = (self.each(amount), self.last(amount));
        let others = self.tokens() - 1;
        (last != each).then(|| {
            let after = self.first() + others;
            [
                (
                    Self::dividing(each * others, each, self.first()),
                    each * others,
                ),
                (Self::dividing(last, last, after), last),
            ]
        })
    }

    /// The tokens that dealt `amount` damage in all, which is this damage and other damage of the
    /// same source to the same recipient.
    #[must_use]
    pub fn joined(self, other: Self, amount: u64) -> Self {
        let tokens = self.tokens().max(other.tokens());
        Self::dividing(
            amount,
            amount.div_ceil(tokens),
            self.first().min(other.first()),
        )
    }

    /// The same tokens in another layout, or [`Dealers::ONE`] in one that holds no stacks.
    #[must_use]
    pub fn relayout<M: Layout>(self) -> Dealers<M> {
        Dealers {
            place: M::Multiplicity::of(self.place.get()).unwrap_or_default(),
            ..Dealers::of(self.tokens(), self.each.get())
        }
    }
}

const _: () = assert!(size_of::<Dealers<Small>>() == 0);

#[cfg(test)]
mod tests {
    use super::Dealers;
    use crate::layout::Large;

    /// One of three 2/2 tokens deals 1 less, and the damage of an unmodified stack is even.
    #[test]
    fn the_last_token_deals_what_is_left() {
        let three = Dealers::<Large>::of(3, 2);
        let shares = |amount| [0, 1, 2, 3].map(|place| three.share(amount, place));
        assert_eq!(shares(5), [2, 2, 1, 0]);
        assert_eq!(shares(6), [2, 2, 2, 0]);
        assert!(three.last_apart(6).is_none());
        let [(others, dealt), (last, rest)] = three.last_apart(5).expect("an uneven division");
        assert_eq!((others.tokens(), others.each(dealt), dealt), (2, 2, 4));
        assert_eq!((last.tokens(), last.first(), rest), (1, 2, 1));
    }

    /// A shield that prevents 4 of 6 damage leaves one token's 2 damage.
    #[test]
    fn tokens_whose_damage_is_all_prevented_deal_none() {
        let left = Dealers::<Large>::dividing(2, 2, 0);
        assert_eq!(
            (left.tokens(), left.share(2, 0), left.share(2, 1)),
            (1, 2, 0)
        );
    }
}
