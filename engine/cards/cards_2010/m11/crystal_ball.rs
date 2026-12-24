// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Ball {3}
//! Artifact
//!
//! {1}, {T}: Scry 2. (Look at the top two cards of your library, then put any number of them on the
//! bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 25ac0b32a050, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalBall
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&scry(you(), 2))
    ])
    .card();
