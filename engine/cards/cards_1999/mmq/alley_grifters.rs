// Generated from the card store by `just card header`: notes go below the end marker.
//! Alley Grifters {1}{B}{B}
//! Creature — Human Mercenary, 2/2
//!
//! Whenever this creature becomes blocked, defending player discards a card.
// End of the generated card header.
// Provisional (unread 9bb4c3e6108f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlleyGrifters
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&discard(defending_player(), 1))
    ])
    .card();
