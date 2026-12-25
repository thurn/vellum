// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Enchantress {2}{G}
//! Creature — Human Druid, 2/2
//!
//! This creature gets +1/+1 for each enchantment on the battlefield.
// End of the generated card header.
// Provisional (unread 132f050d041d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaEnchantress
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::Types(Types::ENCHANTMENT))),
            &Amount::Count(&permanents(Filter::Types(Types::ENCHANTMENT))),
            PtSigns::Plus,
        )],
    })])
    .card();
