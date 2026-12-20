// Generated from the card store by `just card header`: notes go below the end marker.
//! Dinotomaton {3}{R}
//! Artifact Creature — Dinosaur Gnome, 4/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, target creature you control gains menace until end of turn.
// End of the generated card header.
// Phase draft bd8a7b5ffeb5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dinotomaton
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))])
    .card();
