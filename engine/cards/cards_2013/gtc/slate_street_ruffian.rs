// Generated from the card store by `just card header`: notes go below the end marker.
//! Slate Street Ruffian {2}{B}
//! Creature — Human Warrior, 2/2
//!
//! Whenever this creature becomes blocked, defending player discards a card.
// End of the generated card header.
// Provisional (unread 40feb45f5fec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlateStreetRuffian
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&discard(defending_player(), 1))
    ])
    .card();
