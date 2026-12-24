// Generated from the card store by `just card header`: notes go below the end marker.
//! Tivadar's Crusade {1}{W}{W}
//! Sorcery
//!
//! Destroy all Goblins.
// End of the generated card header.
// Provisional (unread 666427c352ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TivadarsCrusade
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Goblin))))])
    .card();
