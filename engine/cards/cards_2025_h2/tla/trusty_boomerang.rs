// Generated from the card store by `just card header`: notes go below the end marker.
//! Trusty Boomerang {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{1}, {T}: Tap target creature. Return Trusty Boomerang to its owner's
//! hand."
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustyBoomerang
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                return_to_hand(granter()),
            ]))],
    )
    .card();
