// Generated from the card store by `just card header`: notes go below the end marker.
//! Crash the Party {5}{G}
//! Instant
//!
//! Create a tapped 4/4 green Rhino Warrior creature token for each tapped creature you control.
// End of the generated card header.
// Phase draft b60d9b788d66: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Crash the Party
static RHINO_WARRIOR: CardDef = Token::RhinoWarriorToken.card();

pub static CARD: CardDef = Printed::CrashTheParty
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &RHINO_WARRIOR,
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Tapped,
        ]))),
        Arrival::TAPPED,
    ))])
    .card()
    .creating(&[&RHINO_WARRIOR]);
