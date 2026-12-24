// Generated from the card store by `just card header`: notes go below the end marker.
//! Crude Bent Blade {2}{B}
//! Artifact — Equipment
//!
//! When this Equipment enters, target opponent sacrifices a creature of their choice.
//! Equipped creature gets +2/+1.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 3b28dca471de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrudeBentBlade
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sacrifice_chosen(
                target_player(),
                Filter::Types(Types::CREATURE),
                1,
            )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
