// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Forge-Chanter {1}{R}
//! Creature — Dwarf Wizard, 1/3
//!
//! Ward—Pay 2 life. (Whenever this creature becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays 2 life.)
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 111228f3651f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenForgeChanter
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(2)])),
        Ability::prowess(),
    ])
    .card();
