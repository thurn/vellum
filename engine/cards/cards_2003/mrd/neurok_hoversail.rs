// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Hoversail {1}
//! Artifact — Equipment
//!
//! Equipped creature has flying.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 9987db3da520, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokHoversail
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
