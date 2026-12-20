// Generated from the card store by `just card header`: notes go below the end marker.
//! Minister of Impediments {2}{W/U}
//! Creature — Human Advisor, 1/1
//!
//! ({W/U} can be paid with either {W} or {U}.)
//! {T}: Tap target creature.
// End of the generated card header.
// Phase draft 338af9fbf542: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinisterOfImpediments
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))])
    .card();
