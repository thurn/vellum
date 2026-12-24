// Generated from the card store by `just card header`: notes go below the end marker.
//! Brawler's Plate {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has trample. (It can deal excess combat damage to the player or
//! planeswalker it's attacking.)
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 5f7c4d4ed42e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrawlersPlate
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card();
