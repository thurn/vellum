// Generated from the card store by `just card header`: notes go below the end marker.
//! Golem-Skin Gauntlets {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 for each Equipment attached to it.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread be8f77fb9efa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolemSkinGauntlets
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&Objects::AttachedTo),
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
