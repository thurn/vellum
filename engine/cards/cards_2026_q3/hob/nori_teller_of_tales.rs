// Generated from the card store by `just card header`: notes go below the end marker.
//! Nori, Teller of Tales {1}{R/W}
//! Legendary Creature — Dwarf Bard, 2/2
//!
//! Whenever Nori attacks, target attacking creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 20e3776fcbee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoriTellerOfTales
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
