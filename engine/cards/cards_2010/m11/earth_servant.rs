// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Servant {5}{R}
//! Creature — Elemental, 4/4
//!
//! This creature gets +0/+1 for each Mountain you control.
// End of the generated card header.
// Provisional (unread 99b6afce59af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthServant
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Fixed(0),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Whose(&Players::You),
            ]))),
            PtSigns::Plus,
        )],
    })])
    .card();
