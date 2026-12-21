// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiderwig Boggart {2}{B}
//! Creature — Goblin Shaman, 2/2
//!
//! When this creature enters, target creature gains fear until end of turn. (It can't be blocked
//! except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Phase draft 51e3a195ce33: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderwigBoggart
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FEAR)],
            Duration::EndOfTurn,
        ))])
    .card();
