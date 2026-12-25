// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Honor Guard {1}{W}
//! Creature — Human Knight, 2/2
//!
//! This creature gets +1/+0 for each legendary creature you control.
// End of the generated card header.
// Provisional (unread 8529d33a63df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishHonorGuard
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();
