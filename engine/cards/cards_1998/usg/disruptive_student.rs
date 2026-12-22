// Generated from the card store by `just card header`: notes go below the end marker.
//! Disruptive Student {2}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Counter target spell unless its controller pays {1}.
// End of the generated card header.
// Phase draft 447ce67fa14b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptiveStudent
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .card();
