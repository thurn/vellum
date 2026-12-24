// Generated from the card store by `just card header`: notes go below the end marker.
//! Gateway Plaza
//! Land — Gate
//!
//! This land enters tapped.
//! When this land enters, sacrifice it unless you pay {1}.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread ed496afb65e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatewayPlaza
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&unless_pays(&sacrifice(this()), you(), mana("{1}"))),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
