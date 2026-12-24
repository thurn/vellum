// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtcast {4}{U}
//! Sorcery
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Draw two cards.
// End of the generated card header.
// Provisional (unread 2c29ddd918db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thoughtcast
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell().effect(&draw(you(), 2)),
    ])
    .card();
