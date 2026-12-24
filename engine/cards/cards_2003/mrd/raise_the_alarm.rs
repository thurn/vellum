// Generated from the card store by `just card header`: notes go below the end marker.
//! Raise the Alarm {1}{W}
//! Instant
//!
//! Create two 1/1 white Soldier creature tokens.
// End of the generated card header.
// Provisional (unread 91622180be43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Raise the Alarm
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::RaiseTheAlarm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SOLDIER, 2))])
    .card()
    .creating(&[&SOLDIER]);
