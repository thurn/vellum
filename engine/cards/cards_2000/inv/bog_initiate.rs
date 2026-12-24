// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Initiate {1}{B}
//! Creature — Human Wizard, 1/1
//!
//! {1}: Add {B}.
// End of the generated card header.
// Provisional (unread 77ef690ce82d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogInitiate
    .abilities(&[Ability::mana(
        Cost::mana(mana("{1}")),
        ManaSet::one(ManaColor::Black),
    )])
    .card();
