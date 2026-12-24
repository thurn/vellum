// Generated from the card store by `just card header`: notes go below the end marker.
//! Envoy of Okinec Ahau {2}{W}
//! Creature — Cat Advisor, 3/3
//!
//! {4}{W}: Create a 1/1 colorless Gnome artifact creature token.
// End of the generated card header.
// Provisional (unread 49250ae5e107, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Envoy of Okinec Ahau
static GNOME: CardDef = Token::GnomeToken.card();

pub static CARD: CardDef = Printed::EnvoyOfOkinecAhau
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&create_tokens(you(), &GNOME, 1)),
    ])
    .card()
    .creating(&[&GNOME]);
