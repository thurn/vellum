// Generated from the card store by `just card header`: notes go below the end marker.
//! Baloth Null {4}{B}{G}
//! Creature — Zombie Beast, 4/5
//!
//! When this creature enters, return up to two target creature cards from your graveyard to your
//! hand.
// End of the generated card header.
// Phase draft fbf049eb554f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalothNull
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
