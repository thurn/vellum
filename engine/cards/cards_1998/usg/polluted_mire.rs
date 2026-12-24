// Generated from the card store by `just card header`: notes go below the end marker.
//! Polluted Mire
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 4444fc059b9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PollutedMire
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
