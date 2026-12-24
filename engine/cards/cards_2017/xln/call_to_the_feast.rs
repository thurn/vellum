// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to the Feast {2}{W}{B}
//! Sorcery
//!
//! Create three 1/1 white Vampire creature tokens with lifelink.
// End of the generated card header.
// Provisional (unread d454b6d15d47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Call to the Feast
static VAMPIRE: CardDef = Token::VampireTokenW.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::CallToTheFeast
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &VAMPIRE, 3))])
    .card()
    .creating(&[&VAMPIRE]);
