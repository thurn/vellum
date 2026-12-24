// Generated from the card store by `just card header`: notes go below the end marker.
//! Sworn Companions {2}{W}
//! Sorcery
//!
//! Create two 1/1 white Soldier creature tokens with lifelink.
// End of the generated card header.
// Provisional (unread 78cceca6ddce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sworn Companions
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::SwornCompanions
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SOLDIER, 2))])
    .card()
    .creating(&[&SOLDIER]);
