// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Auramancy {1}{W}
//! Enchantment
//!
//! Other enchantments you control have shroud. (A permanent with shroud can't be the target of
//! spells or abilities.)
//! Enchanted creatures you control have shroud.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreaterAuramancy
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                yours(),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Enchanted { ours: false },
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .card();
