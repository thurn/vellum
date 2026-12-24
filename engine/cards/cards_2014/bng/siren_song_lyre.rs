// Generated from the card store by `just card header`: notes go below the end marker.
//! Siren Song Lyre {2}
//! Artifact — Equipment
//!
//! Equipped creature has "{2}, {T}: Tap target creature."
//! Equip {2}
// End of the generated card header.
// Provisional (unread b4769df76232, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SirenSongLyre
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
