// Generated from the card store by `just card header`: notes go below the end marker.
//! Ur-Golem's Eye {4}
//! Artifact
//!
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (unread 08e0b17be967, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrGolemsEye
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])
    .card();
