// Generated from the card store by `just card header`: notes go below the end marker.
//! Secure the Wastes {X}{W}
//! Instant
//!
//! Create X 1/1 white Warrior creature tokens.
// End of the generated card header.
// Provisional (unread 9255537f31a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Secure the Wastes
static WARRIOR: CardDef = Token::WarriorTokenW.card();

pub static CARD: CardDef = Printed::SecureTheWastes
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &WARRIOR,
        Amount::X,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&WARRIOR]);
