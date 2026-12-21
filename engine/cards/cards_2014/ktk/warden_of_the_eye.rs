// Generated from the card store by `just card header`: notes go below the end marker.
//! Warden of the Eye {2}{U}{R}{W}
//! Creature — Djinn Wizard, 3/3
//!
//! When this creature enters, return target noncreature, nonland card from your graveyard to your
//! hand.
// End of the generated card header.
// Phase draft 050853bcbf1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardenOfTheEye
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
