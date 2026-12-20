// Generated from the card store by `just card header`: notes go below the end marker.
//! Raise the Alarm {1}{W}
//! Instant
//!
//! Create two 1/1 white Soldier creature tokens.
// End of the generated card header.
// Phase draft 91622180be43: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Raise the Alarm
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::RaiseTheAlarm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SOLDIER, 2))])
    .card()
    .creating(&[&SOLDIER]);
