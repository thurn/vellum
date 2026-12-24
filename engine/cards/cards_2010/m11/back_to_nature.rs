// Generated from the card store by `just card header`: notes go below the end marker.
//! Back to Nature {1}{G}
//! Instant
//!
//! Destroy all enchantments.
// End of the generated card header.
// Provisional (unread 7d9832ca86e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BackToNature
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
