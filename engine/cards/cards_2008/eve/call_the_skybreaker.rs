// Generated from the card store by `just card header`: notes go below the end marker.
//! Call the Skybreaker {5}{U/R}{U/R}
//! Sorcery
//!
//! Create a 5/5 blue and red Elemental creature token with flying.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (unread 637978d50a05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Call the Skybreaker
static ELEMENTAL: CardDef = Token::ElementalTokenUr.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::CallTheSkybreaker
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELEMENTAL, 1))])
    .casting(&[CastingOption::Retrace])
    .card()
    .creating(&[&ELEMENTAL]);
