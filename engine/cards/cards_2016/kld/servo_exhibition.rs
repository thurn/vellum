// Generated from the card store by `just card header`: notes go below the end marker.
//! Servo Exhibition {1}{W}
//! Sorcery
//!
//! Create two 1/1 colorless Servo artifact creature tokens.
// End of the generated card header.
// Provisional (unread 9af56182e628, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Servo Exhibition
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::ServoExhibition
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SERVO, 2))])
    .card()
    .creating(&[&SERVO]);
