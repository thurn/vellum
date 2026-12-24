// Generated from the card store by `just card header`: notes go below the end marker.
//! Conduit Pylons
//! Land — Desert
//!
//! When this land enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread a3464acfdf9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConduitPylons
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
