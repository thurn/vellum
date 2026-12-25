// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran's Powerblade {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Equip Soldier {W}
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread a3cec34b59c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Equip Soldier": a Soldier you control.
static SOLDIER_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Soldier),
]))];

pub static CARD: CardDef = Printed::VeteransPowerblade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::equip_quality(&SOLDIER_YOU_CONTROL, mana("{W}")),
        Ability::equip(mana("{2}")),
    ])
    .card();
