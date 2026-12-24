// Generated from the card store by `just card header`: notes go below the end marker.
//! Hard-Won Jitte {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature has double strike.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 392b2cc6049d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HardWonJitte
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
