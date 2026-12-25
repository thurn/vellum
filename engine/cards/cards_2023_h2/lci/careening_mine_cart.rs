// Generated from the card store by `just card header`: notes go below the end marker.
//! Careening Mine Cart {3}
//! Artifact — Vehicle, 3/3
//!
//! Whenever this Vehicle attacks, create a Treasure token. (It's an artifact with "{T}, Sacrifice
//! this token: Add one mana of any color.")
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 904b7e9c1284, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CareeningMineCart
    .abilities(&[
        whenever_attacks(&create_tokens(you(), &TREASURE, 1)),
        Ability::crew(1),
    ])
    .card()
    .creating(&[&TREASURE]);
