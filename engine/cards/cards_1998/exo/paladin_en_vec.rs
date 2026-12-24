// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin en-Vec {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! First strike, protection from black and from red (This creature deals combat damage before
//! creatures without first strike. It can't be blocked, targeted, dealt damage, or enchanted by
//! anything black or red.)
// End of the generated card header.
// Provisional (unread e506f502e181, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaladinEnVec
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK.union(Colors::RED),
        ))],
    })])
    .card();
