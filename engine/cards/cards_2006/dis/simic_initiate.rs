// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Initiate {G}
//! Creature — Human Mutant, 0/0
//!
//! Graft 1 (This creature enters with a +1/+1 counter on it. Whenever another creature enters, you
//! may move a +1/+1 counter from this creature onto it.)
// End of the generated card header.
// Provisional (unread 9b2b99c782f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicInitiate
    .abilities(&[Ability::graft(1), Ability::graft_move()])
    .card();
