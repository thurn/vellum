// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Grotesque {6}{B}
//! Creature — Zombie, 3/6
//!
//! This creature gets +1/+0 for each artifact you control.
// End of the generated card header.
// Provisional (unread f3067b7886a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimGrotesque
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
