// Generated from the card store by `just card header`: notes go below the end marker.
//! Militant Inquisitor {2}{W}
//! Creature — Human Cleric, 2/3
//!
//! This creature gets +1/+0 for each Equipment you control.
// End of the generated card header.
// Provisional (unread f1cd536f532f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MilitantInquisitor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();
