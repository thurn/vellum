// Generated from the card store by `just card header`: notes go below the end marker.
//! Port Inspector {1}{U}
//! Creature — Human, 1/2
//!
//! Whenever this creature becomes blocked, you may look at defending player's hand.
// End of the generated card header.
// Provisional (unread d7202ab7e485, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PortInspector
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED)
        .effect(&may(you(), &look_at(you(), hand_of(&defending_player()))))])
    .card();
