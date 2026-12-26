// Generated from the card store by `just card header`: notes go below the end marker.
//! Ministrant of Obligation {2}{W}
//! Creature — Human Cleric, 2/1
//!
//! Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with
//! flying.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ministrant of Obligation
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 2);

pub static CARD: CardDef = Printed::MinistrantOfObligation
    .abilities(&[Ability::afterlife(&SPIRITS)])
    .card()
    .creating(&[&SPIRIT]);
