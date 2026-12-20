// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Fogbringer {3}{U}
//! Creature — Bird Wizard, 2/1
//!
//! Flying
//! When this creature enters, return target land to its owner's hand.
// End of the generated card header.
// Phase draft ed1d96dc3671: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenFogbringer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&return_to_hand(target()))])
    .card();
