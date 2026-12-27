// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Nissa {G}
//! Legendary Enchantment
//!
//! When Oath of Nissa enters, look at the top three cards of your library. You may reveal a
//! creature, land, or planeswalker card from among them and put it into your hand. Put the rest on
//! the bottom of your library in any order.
//! You may spend mana as though it were mana of any color to cast planeswalker spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathOfNissa
    .abilities(&[
        when_enters(&dig(
            you(),
            3,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
                Filter::Types(Types::PLANESWALKER),
            ]))),
            LibraryOrder::Any,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAsAnyColorToCast(Filter::Types(Types::PLANESWALKER)),
            when: When::AsUsual,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
