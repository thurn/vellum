// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Yeti {2}{G}{G}
//! Creature — Yeti, */4
//!
//! Sylvan Yeti's power is equal to the number of cards in your hand.
// End of the generated card header.
// Provisional (unread e1922032145f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanYeti
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&hand_of(&Players::You)))],
    })])
    .card();
