// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Sky {2}{U}
//! Enchantment
//!
//! As this enchantment enters, choose a color.
//! All nonland permanents are the chosen color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiftingSky
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Not(&Filter::Types(Types::LAND))),
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
        }),
    ])
    .card();
