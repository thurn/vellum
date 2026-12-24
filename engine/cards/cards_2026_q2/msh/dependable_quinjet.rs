// Generated from the card store by `just card header`: notes go below the end marker.
//! Dependable Quinjet {3}
//! Artifact — Vehicle, 3/3
//!
//! Flying
//! {T}: Add one mana of any color.
//! Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 117b971dfac7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DependableQuinjet
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::crew(4),
    ])
    .card();
