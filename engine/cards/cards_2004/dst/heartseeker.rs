// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartseeker {4}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1 and has "{T}, Unattach Heartseeker: Destroy target creature."
//! Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Heartseeker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{5}")),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::unattach_granter(),
    ]))
    .target(&TargetSpec::creature())
    .effect(&destroy(target()))])
    .card();
