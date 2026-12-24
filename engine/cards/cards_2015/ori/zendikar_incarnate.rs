// Generated from the card store by `just card header`: notes go below the end marker.
//! Zendikar Incarnate {2}{R}{G}
//! Creature — Elemental, */4
//!
//! Zendikar Incarnate's power is equal to the number of lands you control.
// End of the generated card header.
// Provisional (unread 4a2493d32e6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZendikarIncarnate
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
