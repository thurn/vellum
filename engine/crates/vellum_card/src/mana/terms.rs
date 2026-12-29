//! Builders for the terms of a mana ability's product ([`Term`]) that name a counted amount or
//! different colors.

use super::{Kinds, ManaColor, Term};
use crate::effect::Amount;

impl Term {
    /// "One mana of this artifact's last noted type" ([`Kinds::LastNoted`]).
    pub const fn last_noted() -> Term {
        Term {
            kinds: Kinds::LastNoted,
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// "Double the amount of each type of unspent mana you have", as Doubling Cube says: for
    /// each type, as much again as is unspent once the cost is paid
    /// ([CR 106.1b](https://yawgatog.com/resources/magic-rules/#R1061b): "There are six types of
    /// mana: white, blue, black, red, green, and colorless."). The new mana has none of the
    /// restrictions on the old. The product of an [`crate::Ability::mana_of`].
    pub const DOUBLE_UNSPENT: [Term; 6] = [
        Term::unspent_again(ManaColor::White),
        Term::unspent_again(ManaColor::Blue),
        Term::unspent_again(ManaColor::Black),
        Term::unspent_again(ManaColor::Red),
        Term::unspent_again(ManaColor::Green),
        Term::unspent_again(ManaColor::Colorless),
    ];

    const fn unspent_again(color: ManaColor) -> Term {
        Term {
            kinds: Kinds::Fixed(1 << color.index()),
            amount: Amount::UnspentManaOf(crate::Players::You, color),
            uniform: false,
        }
    }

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
    /// `amount` mana of any one of the colors marked on this card as its player built their deck
    /// ([`crate::Ability::deck_colors`]), as "Add one mana of either of the circled colors." says.
    /// The marks are copied with the card's text ([CR 707.2]). A permanent given only this
    /// ability has no marks, so it makes no mana (see CR 106.5). Cryptic Spires.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    pub const fn deck_colors(amount: u8) -> Term {
        Term {
            kinds: Kinds::DeckColors,
            amount: Amount::Fixed(amount),
            uniform: amount > 1,
        }
    }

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
