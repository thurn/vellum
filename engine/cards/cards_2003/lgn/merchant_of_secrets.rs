// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant of Secrets {2}{U}
//! Creature — Human Wizard, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 5a4f3665d4dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerchantOfSecrets
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
