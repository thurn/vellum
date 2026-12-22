// Generated from the card store by `just card header`: notes go below the end marker.
//! Gateway Plaza
//! Land — Gate
//!
//! This land enters tapped.
//! When this land enters, sacrifice it unless you pay {1}.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft ed496afb65e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatewayPlaza
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&unless_pays(&sacrifice(this()), you(), mana("{1}"))),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
