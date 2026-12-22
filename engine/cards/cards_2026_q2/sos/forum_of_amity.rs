// Generated from the card store by `just card header`: notes go below the end marker.
//! Forum of Amity
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
//! {2}{W}{B}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your
//! graveyard.)
// End of the generated card header.
// Phase draft db917522ed19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
