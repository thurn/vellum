// Generated from the card store by `just card header`: notes go below the end marker.
//! Cadaver Imp {1}{B}{B}
//! Creature — Imp, 1/1
//!
//! Flying
//! When this creature enters, you may return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 5c8d228a7968: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CadaverImp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
