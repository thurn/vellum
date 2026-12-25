// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus Field
//! Land
//!
//! Hexproof
//! This land enters tapped.
//! When this land enters, sacrifice two lands.
//! {T}: Add three mana of any one color.
// End of the generated card header.
// Provisional (unread f3b64b899c53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusField
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&sacrifice_chosen(you(), Filter::Types(Types::LAND), 2)),
        Ability::tap_for_mana(ManaSet::any_color(3)),
    ])
    .card();
