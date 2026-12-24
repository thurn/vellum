// Generated from the card store by `just card header`: notes go below the end marker.
//! Air-Cult Elemental {4}{U}{U}
//! Creature — Elemental, 2/5
//!
//! Flying
//! Whirlwind — When this creature enters, return up to one other target creature to its owner's
//! hand.
// End of the generated card header.
// Phase draft 72734c5fdd89: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirCultElemental
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&return_to_hand(target()))])
    .flavor_words(&[FlavorWord::new(0, "Whirlwind")])
    .card();
