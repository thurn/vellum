//! Empower Jace ([CR 701.71a]): the token it creates and its instruction by number.
//!
//! [CR 701.71a]: https://yawgatog.com/resources/magic-rules/#R70171a

use super::KeywordEffect;
use crate::ability::Ability;
use crate::definition::card;
use crate::effect::build::{draw, surveil, you};
use crate::effect::{Amount, Effect};
use crate::phrases::unprinted_token;
use crate::{CardDef, Colors, Subtype, Subtypes, Supertypes, Types};

/// The token that empower Jace creates ([CR 701.71a]): "a blue Jace planeswalker token with 0
/// loyalty, '[-1]: Surveil 1,' and '[-3]: Draw a card.'" It is defined here, and not from a
/// constant of the card store, because [`KeywordEffect::EmpowerJace`] always creates this one.
///
/// [CR 701.71a]: https://yawgatog.com/resources/magic-rules/#R70171a
pub static JACE_TOKEN: CardDef = card(
    "Jace Token",
    &[unprinted_token(
        "Jace Token",
        Supertypes::NONE,
        Types::PLANESWALKER,
        Subtypes::of(&[Subtype::Jace]),
        Colors::BLUE,
        None,
    )
    .loyalty(0)
    .abilities(&[
        Ability::loyalty(-1).effect(&surveil(you(), 1)),
        Ability::loyalty(-3).effect(&draw(you(), 1)),
    ])],
);

/// The largest fixed N of [`empower_jace`].
pub const EMPOWER_JACE_MOST: u8 = 10;

/// Empower Jace's instructions, by N. A const fn cannot make a static of its argument, so each
/// N has its entry here.
static BY_NUMBER: [KeywordEffect; EMPOWER_JACE_MOST as usize + 1] = {
    let mut effects =
        [KeywordEffect::EmpowerJace(Amount::Fixed(0)); EMPOWER_JACE_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= EMPOWER_JACE_MOST {
        effects[n as usize] = KeywordEffect::EmpowerJace(Amount::Fixed(n));
        n += 1;
    }
    effects
};

/// "Empower Jace N" ([`KeywordEffect::EmpowerJace`]), as "Empower Jace 6." (Protege's Awakening)
/// says. The amount is a number up to [`EMPOWER_JACE_MOST`] or the X of the spell or ability; any
/// other fails to build. A card that counts something, as "empower Jace X, where X is the number
/// of creatures you control" does, writes `Effect::Keyword(&KeywordEffect::EmpowerJace(amount))`
/// itself.
pub const fn empower_jace(amount: Amount) -> Effect {
    if let Amount::X = amount {
        return Effect::Keyword(&KeywordEffect::EmpowerJace(Amount::X));
    }
    let Amount::Fixed(n) = amount else {
        panic!("for a counted amount, write KeywordEffect::EmpowerJace itself");
    };
    assert!(n <= EMPOWER_JACE_MOST, "empower Jace runs from 0 to 10");
    Effect::Keyword(&BY_NUMBER[n as usize])
}
