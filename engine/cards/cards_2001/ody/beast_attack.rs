// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast Attack {2}{G}{G}{G}
//! Instant
//!
//! Create a 4/4 green Beast creature token.
//! Flashback {2}{G}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 37c86b7a9220: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Beast Attack
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::BeastAttack
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BEAST, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{G}{G}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&BEAST]);
