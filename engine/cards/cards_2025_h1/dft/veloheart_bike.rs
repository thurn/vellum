// Generated from the card store by `just card header`: notes go below the end marker.
//! Veloheart Bike {2}{G}
//! Artifact — Vehicle, 4/2
//!
//! When this Vehicle enters, you gain 2 life.
//! {T}: Add one mana of any color.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 71b9b2bdfef7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeloheartBike
    .abilities(&[
        when_enters(&gain_life(you(), 2)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::crew(2),
    ])
    .card();
