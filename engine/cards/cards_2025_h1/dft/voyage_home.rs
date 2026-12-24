// Generated from the card store by `just card header`: notes go below the end marker.
//! Voyage Home {5}{W}{U}
//! Sorcery
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! You draw three cards and gain 3 life.
// End of the generated card header.
// Provisional (unread 975ddc1b759a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoyageHome
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell().effect(&sequence(&[draw(you(), 3), gain_life(you(), 3)])),
    ])
    .card();
