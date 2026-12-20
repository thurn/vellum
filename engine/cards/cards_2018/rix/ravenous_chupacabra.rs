// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Chupacabra {2}{B}{B}
//! Creature — Beast Horror, 2/2
//!
//! When this creature enters, destroy target creature an opponent controls.
// End of the generated card header.
// Phase draft e3804d112a95: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousChupacabra
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
