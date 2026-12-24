// Generated from the card store by `just card header`: notes go below the end marker.
//! Oltec Cloud Guard {3}{W}
//! Creature — Human Soldier, 3/2
//!
//! Flying
//! When this creature enters, create a 1/1 colorless Gnome artifact creature token.
// End of the generated card header.
// Provisional (unread fadfceabcae1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oltec Cloud Guard
static GNOME: CardDef = Token::GnomeToken.card();

pub static CARD: CardDef = Printed::OltecCloudGuard
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &GNOME, 1))])
    .card()
    .creating(&[&GNOME]);
