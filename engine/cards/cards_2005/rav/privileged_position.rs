// Generated from the card store by `just card header`: notes go below the end marker.
//! Privileged Position {2}{G/W}{G/W}{G/W}
//! Enchantment
//!
//! ({G/W} can be paid with either {G} or {W}.)
//! Other permanents you control have hexproof. (They can't be the targets of spells or abilities
//! your opponents control.)
// End of the generated card header.
// Provisional (unread 3847aa5b19c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrivilegedPosition
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::Whose(&Players::You))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .card();
