// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Suit {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and is a Spider Hero in addition to its other types.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderSuit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddSubtype(Subtype::Spider),
                Modification::AddSubtype(Subtype::Hero),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
