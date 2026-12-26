// Generated from the card store by `just card header`: notes go below the end marker.
//! Syndicate Messenger {3}{W}
//! Creature — Bird, 2/3
//!
//! Flying
//! Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with
//! flying.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Syndicate Messenger
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 1);

pub static CARD: CardDef = Printed::SyndicateMessenger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::afterlife(&SPIRITS)])
    .card()
    .creating(&[&SPIRIT]);
