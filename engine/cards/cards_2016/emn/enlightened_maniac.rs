// Generated from the card store by `just card header`: notes go below the end marker.
//! Enlightened Maniac {3}{U}
//! Creature — Human, 0/2
//!
//! When this creature enters, create a 3/2 colorless Eldrazi Horror creature token.
// End of the generated card header.
// Provisional (unread a47dcc1c5156, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Enlightened Maniac
static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

pub static CARD: CardDef = Printed::EnlightenedManiac
    .abilities(&[when_enters(&create_tokens(you(), &ELDRAZI_HORROR, 1))])
    .card()
    .creating(&[&ELDRAZI_HORROR]);
