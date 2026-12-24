// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault of Whispers
//! Artifact Land
//!
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (unread 8bb78b37b552, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaultOfWhispers
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
