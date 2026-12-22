// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush of Wurms {6}{G}{G}{G}
//! Sorcery
//!
//! Create three 6/6 green Wurm creature tokens.
//! Flashback {9}{G}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 8f525564dc75: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Crush of Wurms
static WURM: CardDef = Token::WurmToken.card();

pub static CARD: CardDef = Printed::CrushOfWurms
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &WURM, 3))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{9}{G}{G}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&WURM]);
