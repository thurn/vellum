// Generated from the card store by `just card header`: notes go below the end marker.
//! Assembly Specialist {1}{W}
//! Artifact Creature — Borg, 1/1
//!
//! When this creature enters, create a 1/1 colorless Borg artifact creature token.
// End of the generated card header.
// Phase draft 19c926deeeea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Assembly Specialist
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::AssemblySpecialist
    .abilities(&[when_enters(&create_tokens(you(), &BORG, 1))])
    .card()
    .creating(&[&BORG]);
