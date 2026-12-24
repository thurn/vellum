// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunting Pack {5}{G}{G}
//! Instant
//!
//! Create a 4/4 green Beast creature token.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (unread c03063d0d27e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hunting Pack
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::HuntingPack
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &BEAST, 1)),
        Ability::storm(),
    ])
    .card()
    .creating(&[&BEAST]);
