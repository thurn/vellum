// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Bola {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{T}, Unattach Leonin Bola: Tap target creature."
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninBola
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::unattach_granter(),
    ]))
    .target(&TargetSpec::creature())
    .effect(&Effect::Tap(target()))])
    .card();
