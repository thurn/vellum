// Generated from the card store by `just card header`: notes go below the end marker.
//! Servo Exhibition {1}{W}
//! Sorcery
//!
//! Create two 1/1 colorless Servo artifact creature tokens.
// End of the generated card header.
// Phase draft 9af56182e628: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Servo Exhibition
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::ServoExhibition
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SERVO, 2))])
    .card()
    .creating(&[&SERVO]);
