// Generated from the card store by `just card header`: notes go below the end marker.
//! Chatterstorm {1}{G}
//! Sorcery
//!
//! Create a 1/1 green Squirrel creature token.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (unread 611ac3dbc036, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chatterstorm
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::Chatterstorm
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &SQUIRREL, 1)),
        Ability::storm(),
    ])
    .card()
    .creating(&[&SQUIRREL]);
