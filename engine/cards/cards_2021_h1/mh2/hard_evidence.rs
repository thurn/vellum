// Generated from the card store by `just card header`: notes go below the end marker.
//! Hard Evidence {U}
//! Sorcery
//!
//! Create a 0/3 blue Crab creature token.
//! Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread cf9484e928c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hard Evidence
use crate::tokens::investigate;
static CRAB: CardDef = Token::CrabToken.card();

pub static CARD: CardDef = Printed::HardEvidence
    .abilities(&[
        Ability::spell().effect(&sequence(&[create_tokens(you(), &CRAB, 1), investigate()]))
    ])
    .card()
    .creating(&[&CRAB, &crate::tokens::CLUE]);
