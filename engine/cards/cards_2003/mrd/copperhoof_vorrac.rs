// Generated from the card store by `just card header`: notes go below the end marker.
//! Copperhoof Vorrac {3}{G}{G}
//! Creature — Boar Beast, 2/2
//!
//! This creature gets +1/+1 for each untapped permanent your opponents control.
// End of the generated card header.
// Provisional (unread 45525166b01f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperhoofVorrac
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::EachOpponent),
                Filter::Not(&Filter::Tapped),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::EachOpponent),
                Filter::Not(&Filter::Tapped),
            ]))),
            PtSigns::Plus,
        )],
    })])
    .card();
