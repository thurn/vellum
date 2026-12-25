// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Shrieker {3}{B}
//! Creature — Zombie, 0/1
//!
//! Flying
//! This creature gets +1/+0 for each artifact you control.
// End of the generated card header.
// Provisional (unread 4f101da71140, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimShrieker
    .keywords(Keywords::FLYING)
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
