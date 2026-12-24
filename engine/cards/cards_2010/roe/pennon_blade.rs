// Generated from the card store by `just card header`: notes go below the end marker.
//! Pennon Blade {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each creature you control.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread bc70f6583f90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PennonBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card();
