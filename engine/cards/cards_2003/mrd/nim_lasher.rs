// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Lasher {2}{B}
//! Creature — Zombie, 1/1
//!
//! This creature gets +1/+0 for each artifact you control.
// End of the generated card header.
// Provisional (unread 6583163b5851, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimLasher
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();
