// Generated from the card store by `just card header`: notes go below the end marker.
//! Sterling Grove {G}{W}
//! Enchantment
//!
//! Other enchantments you control have shroud. (They can't be the targets of spells or abilities.)
//! {1}, Sacrifice this enchantment: Search your library for an enchantment card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 02fec8e7b295, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SterlingGrove
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&search(
            you(),
            Filter::Types(Types::ENCHANTMENT),
            Found::RevealOnTopAfterShuffle,
        )),
    ])
    .card();
