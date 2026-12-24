// Generated from the card store by `just card header`: notes go below the end marker.
//! Screaming Shield {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+3 and has "{2}, {T}: Target player mills three cards."
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread ac9a3b9b0ec6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamingShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 3), Modification::grant(0)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 3))],
    )
    .card();
