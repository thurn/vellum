// Generated from the card store by `just card header`: notes go below the end marker.
//! Screaming Shield {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+3 and has "{2}, {T}: Target player mills three cards."
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft ac9a3b9b0ec6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
