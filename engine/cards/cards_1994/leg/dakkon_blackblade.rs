// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakkon Blackblade {2}{W}{U}{U}{B}
//! Legendary Creature — Human Warrior, */*
//!
//! Dakkon Blackblade's power and toughness are each equal to the number of lands you control.
// End of the generated card header.
// Provisional (unread f5d21600d434, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakkonBlackblade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
