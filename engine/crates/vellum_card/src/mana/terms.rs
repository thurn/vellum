//! Builders for the terms of a mana ability's product ([`Term`]) that name a counted amount.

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
