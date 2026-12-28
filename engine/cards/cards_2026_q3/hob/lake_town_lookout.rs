// Generated from the card store by `just card header`: notes go below the end marker.
//! Lake-town Lookout {W}
//! Creature — Human Scout, 1/1
//!
//! When this creature dies, recruit. (Draw a card, then discard a card. If you discarded a nonland
//! card, create a 1/1 white Human Soldier creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HUMAN_SOLDIER, recruit};

pub static CARD: CardDef = Printed::LakeTownLookout
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&recruit())])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
