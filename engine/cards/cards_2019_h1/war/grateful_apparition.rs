// Generated from the card store by `just card header`: notes go below the end marker.
//! Grateful Apparition {1}{W}
//! Creature — Spirit, 1/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player or planeswalker, proliferate. (Choose any
//! number of permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread d319784f2d74, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GratefulApparition
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER)
            .effect(&Effect::Proliferate),
    ])
    .card();
