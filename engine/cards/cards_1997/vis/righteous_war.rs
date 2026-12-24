// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous War {1}{W}{B}
//! Enchantment
//!
//! White creatures you control have protection from black.
//! Black creatures you control have protection from white.
// End of the generated card header.
// Provisional (unread 70eb4a59c30a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RighteousWar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ])),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLACK),
            ])),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
    ])
    .card();
