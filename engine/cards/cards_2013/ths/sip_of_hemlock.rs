// Generated from the card store by `just card header`: notes go below the end marker.
//! Sip of Hemlock {4}{B}{B}
//! Sorcery
//!
//! Destroy target creature. Its controller loses 2 life.
// End of the generated card header.
// Phase draft e029575bcdcd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SipOfHemlock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 2),
        ]))])
    .card();
