// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Apprentice {1}{U}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}, Sacrifice this creature: Counter target spell.
// End of the generated card header.
// Phase draft 612620504807: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringApprentice
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
