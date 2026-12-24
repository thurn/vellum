// Generated from the card store by `just card header`: notes go below the end marker.
//! Sengir Autocrat {3}{B}
//! Creature — Human, 2/2
//!
//! When this creature enters, create three 0/1 black Serf creature tokens.
//! When this creature leaves the battlefield, exile all Serf tokens.
// End of the generated card header.
// Provisional (unread 671bb7ff4095, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sengir Autocrat
static SERF: CardDef = Token::SerfToken.card();

pub static CARD: CardDef = Printed::SengirAutocrat
    .abilities(&[
        when_enters(&create_tokens(you(), &SERF, 3)),
        Ability::triggered(&Trigger::LEAVES).effect(&exile(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Serf),
            Filter::Token,
        ])))),
    ])
    .card()
    .creating(&[&SERF]);
