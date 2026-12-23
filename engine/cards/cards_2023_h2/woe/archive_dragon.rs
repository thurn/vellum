// Generated from the card store by `just card header`: notes go below the end marker.
//! Archive Dragon {4}{U}{U}
//! Creature — Dragon Wizard, 4/6
//!
//! Flying
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! When this creature enters, scry 2.
// End of the generated card header.
// Phase draft 821a4cb5e7ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchiveDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        when_enters(&scry(you(), 2)),
    ])
    .card();
