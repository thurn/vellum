// Generated from the card store by `just card header`: notes go below the end marker.
//! Forum of Amity
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
//! {2}{W}{B}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your
//! graveyard.)
// End of the generated card header.
// Provisional (unread db917522ed19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForumOfAmity
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{2}{W}{B}"), &[CostPart::TAP]))
            .effect(&surveil(you(), 1)),
    ])
    .card();
