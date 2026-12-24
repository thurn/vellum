// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen's Commission {2}{W}
//! Sorcery
//!
//! Create two 1/1 white Vampire creature tokens with lifelink.
// End of the generated card header.
// Provisional (unread 71fdd9320b61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Queen's Commission
static VAMPIRE: CardDef = Token::VampireTokenW.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::QueensCommission
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &VAMPIRE, 2))])
    .card()
    .creating(&[&VAMPIRE]);
