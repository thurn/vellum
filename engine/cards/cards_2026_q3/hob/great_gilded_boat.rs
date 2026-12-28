// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Gilded Boat {2}{U}
//! Artifact — Vehicle, 4/4
//!
//! Whenever you attack, recruit. (Draw a card, then discard a card. If you discarded a nonland
//! card, create a 1/1 white Human Soldier creature token.)
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HUMAN_SOLDIER, recruit};

pub static CARD: CardDef = Printed::GreatGildedBoat
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&recruit()),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
