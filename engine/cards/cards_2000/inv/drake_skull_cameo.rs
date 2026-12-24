// Generated from the card store by `just card header`: notes go below the end marker.
//! Drake-Skull Cameo {3}
//! Artifact
//!
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread 03ad7faa96a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrakeSkullCameo
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b00_0110,
        amount: 1,
    })])
    .card();
