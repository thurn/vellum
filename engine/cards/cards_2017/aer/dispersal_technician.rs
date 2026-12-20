// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispersal Technician {4}{U}
//! Creature — Vedalken Artificer, 3/2
//!
//! When this creature enters, you may return target artifact to its owner's hand.
// End of the generated card header.
// Phase draft e3a443e198ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DispersalTechnician
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
