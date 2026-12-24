// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter Soldier, Bucky Barnes {W}
//! Legendary Creature — Human Soldier Hero, 2/2
//!
//! Winter Soldier enters tapped.
// End of the generated card header.
// Provisional (unread efb2df4bc548, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinterSoldierBuckyBarnes
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
