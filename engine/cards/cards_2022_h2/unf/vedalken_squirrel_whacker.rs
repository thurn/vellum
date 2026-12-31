// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Squirrel-Whacker {3}{U}
//! Creature — Vedalken Guest, */*
//!
//! As this creature enters, roll a six-sided die twice. Its base power becomes the first result and
//! its base toughness becomes the second result.
//! If you would roll one or more six-sided dice, instead roll them and you may exchange one result
//! with this creature's base power or base toughness.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenSquirrelWhacker
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_rolled_base_pt(6)),
        Ability::replacing(&Replacement::exchanges_die_with_base_pt(6)),
    ])
    .card();
