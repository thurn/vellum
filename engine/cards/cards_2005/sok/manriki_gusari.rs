// Generated from the card store by `just card header`: notes go below the end marker.
//! Manriki-Gusari {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+2 and has "{T}: Destroy target Equipment."
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 38f61898a99c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManrikiGusari
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2), Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Equipment),
        ))
        .effect(&destroy(target()))])
    .card();
