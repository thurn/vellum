// Generated from the card store by `just card header`: notes go below the end marker.
//! Mausoleum Guard {3}{W}
//! Creature — Human Scout, 2/2
//!
//! When this creature dies, create two 1/1 white Spirit creature tokens with flying.
// End of the generated card header.
// Provisional (unread 3d7b02d5c471, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mausoleum Guard
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MausoleumGuard
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SPIRIT, 2))])
    .card()
    .creating(&[&SPIRIT]);
