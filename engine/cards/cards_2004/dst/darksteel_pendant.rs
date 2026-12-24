// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Pendant {2}
//! Artifact
//!
//! Indestructible (Effects that say "destroy" don't destroy this artifact.)
//! {1}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 7ef339247975, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelPendant
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&scry(you(), 1))
    ])
    .card();
