// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Conception {3}{G}{G}
//! Sorcery
//!
//! Create a 3/3 green Beast creature token.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (unread 5ecae79211f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Savage Conception
static BEAST: CardDef = Token::BeastTokenG.card();

pub static CARD: CardDef = Printed::SavageConception
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BEAST, 1))])
    .casting(&[CastingOption::Retrace])
    .card()
    .creating(&[&BEAST]);
