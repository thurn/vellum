// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorgon Flail {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has deathtouch. (Any amount of damage it deals to a creature is
//! enough to destroy that creature.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 8d68ecd76d24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorgonFlail
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
