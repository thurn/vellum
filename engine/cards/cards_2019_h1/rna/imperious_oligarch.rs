// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperious Oligarch {W}{B}
//! Creature — Human Cleric, 2/1
//!
//! Vigilance
//! Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with
//! flying.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Imperious Oligarch
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 1);

pub static CARD: CardDef = Printed::ImperiousOligarch
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::afterlife(&SPIRITS)])
    .card()
    .creating(&[&SPIRIT]);
