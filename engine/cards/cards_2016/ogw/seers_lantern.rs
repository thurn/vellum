// Generated from the card store by `just card header`: notes go below the end marker.
//! Seer's Lantern {3}
//! Artifact
//!
//! {T}: Add {C}.
//! {2}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 302301cb7811, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeersLantern
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&scry(you(), 1)),
    ])
    .card();
