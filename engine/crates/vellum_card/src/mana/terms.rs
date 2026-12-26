//! Builders for the terms of a mana ability's product ([`Term`]) that name a counted amount or
//! different colors.

use super::{Kinds, Term};
use crate::effect::Amount;

impl Term {
    /// `amount` mana of any one of the five colors, as "Add X mana of any one color, where X is
    /// the number of Gates you control." says. All of it is one color, chosen together.
    pub const fn counted_of_one_color(amount: Amount) -> Term {
        Term {
            kinds: Kinds::Fixed(0b1_1111),
            amount,
            uniform: true,
        }
    }

    /// `amount` mana, each of any kind of `kinds` chosen apart, as "Add X mana in any
    /// combination of {U} and/or {R}, where X is Vivi Ornitier's power." says. [`Term::each_of`]
    /// is of a fixed number.
    pub const fn counted_each_of(kinds: u8, amount: Amount) -> Term {
        Term {
            kinds: Kinds::Fixed(kinds),
            amount,
            uniform: false,
        }
    }
}

/// What is left of a [`Term::different_colors`] after some of its colors are chosen, by the
/// number of units left.
static DIFFERENT_LEFT: [[Term; 1]; 4] = [
    [Term::of_different_colors(1)],
    [Term::of_different_colors(2)],
    [Term::of_different_colors(3)],
    [Term::of_different_colors(4)],
];

impl Term {
    /// `amount` mana, each of a different color, as "Add two mana of different colors." says
    /// ([`Kinds::DifferentColors`]).
    ///
    /// # Panics
    ///
    /// Unless `amount` is two to five.
    pub const fn different_colors(amount: u8) -> Term {
        assert!(
            2 <= amount && amount <= 5,
            "two to five different colors can be named"
        );
        Term::of_different_colors(amount)
    }

    const fn of_different_colors(amount: u8) -> Term {
        Term {
            kinds: Kinds::DifferentColors,
            amount: Amount::Fixed(amount),
            uniform: false,
        }
    }

    /// Whether tapping for this term during a payment asks its player for colors: devotion's
    /// one color and each of the different colors are planned apart (see CR 106.4).
    pub const fn asks_color_as_paid(self) -> bool {
        matches!(self.kinds, Kinds::DevotionColor | Kinds::DifferentColors)
    }

    /// The product that asks for the last `units` colors of a [`Term::different_colors`].
    pub fn different_colors_left(units: u8) -> &'static [Term] {
        &DIFFERENT_LEFT[usize::from(units) - 1]
    }
}
