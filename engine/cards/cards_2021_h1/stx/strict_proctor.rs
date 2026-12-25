// Generated from the card store by `just card header`: notes go below the end marker.
//! Strict Proctor {1}{W}
//! Creature — Spirit Cleric, 1/3
//!
//! Flying
//! Whenever a permanent entering causes a triggered ability to trigger, counter that ability unless
//! its controller pays {2}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrictProctor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERING_CAUSES_A_TRIGGER).effect(&unless_pays(
            &counter(Objects::TriggeredOn),
            Players::ControllerOf(Objects::TriggeredOn),
            mana("{2}"),
        )),
    ])
    .card();
