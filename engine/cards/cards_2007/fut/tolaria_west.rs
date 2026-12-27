// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolaria West
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with mana
//! value 0, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolariaWest
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::transmute(mana("{1}{U}{U}")),
    ])
    .card();
