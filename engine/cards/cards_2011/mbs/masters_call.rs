// Generated from the card store by `just card header`: notes go below the end marker.
//! Master's Call {2}{W}
//! Instant
//!
//! Create two 1/1 colorless Myr artifact creature tokens.
// End of the generated card header.
// Phase draft 4386b8ca19cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Master's Call
static MYR: CardDef = Token::MyrToken.card();

pub static CARD: CardDef = Printed::MastersCall
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &MYR, 2))])
    .card()
    .creating(&[&MYR]);
