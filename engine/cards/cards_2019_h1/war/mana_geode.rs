// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Geode {3}
//! Artifact
//!
//! When this artifact enters, scry 1.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread c1522a736d4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaGeode
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
