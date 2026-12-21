// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Dismisser {5}{U}
//! Creature — Vedalken Wizard, 2/2
//!
//! When this creature enters, put target creature on top of its owner's library.
// End of the generated card header.
// Phase draft 84d5d3feb9fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenDismisser
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
