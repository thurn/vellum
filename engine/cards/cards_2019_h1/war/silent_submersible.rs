// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent Submersible {U}{U}
//! Artifact — Vehicle, 2/3
//!
//! Whenever this Vehicle deals combat damage to a player or planeswalker, draw a card.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread c7a7bf01f60a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilentSubmersible
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER)
            .effect(&draw(you(), 1)),
        Ability::crew(2),
    ])
    .card();
