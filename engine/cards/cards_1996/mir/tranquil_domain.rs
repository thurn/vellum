// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquil Domain {1}{G}
//! Instant
//!
//! Destroy all non-Aura enchantments.
// End of the generated card header.
// Provisional (unread 206e64c2c9f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranquilDomain
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Not(&Filter::Subtype(Subtype::Aura)),
    ]))))])
    .card();
