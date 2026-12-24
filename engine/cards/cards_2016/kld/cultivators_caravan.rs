// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultivator's Caravan {3}
//! Artifact — Vehicle, 5/5
//!
//! {T}: Add one mana of any color.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread cea82ea206ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CultivatorsCaravan
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::crew(3),
    ])
    .card();
