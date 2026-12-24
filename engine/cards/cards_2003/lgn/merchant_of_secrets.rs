// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant of Secrets {2}{U}
//! Creature — Human Wizard, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 5a4f3665d4dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerchantOfSecrets
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
