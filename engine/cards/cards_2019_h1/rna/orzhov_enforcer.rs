// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Enforcer {1}{B}
//! Creature — Human Rogue, 1/2
//!
//! Deathtouch
//! Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with
//! flying.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Orzhov Enforcer
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 1);

pub static CARD: CardDef = Printed::OrzhovEnforcer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::afterlife(&SPIRITS)])
    .card()
    .creating(&[&SPIRIT]);
