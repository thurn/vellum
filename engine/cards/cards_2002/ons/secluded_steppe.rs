// Generated from the card store by `just card header`: notes go below the end marker.
//! Secluded Steppe
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! Cycling {W} ({W}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread b7f6c8c56271, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecludedSteppe
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::cycling(mana("{W}")),
    ])
    .card();
