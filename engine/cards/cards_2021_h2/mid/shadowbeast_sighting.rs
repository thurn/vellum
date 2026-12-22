// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowbeast Sighting {3}{G}
//! Sorcery
//!
//! Create a 4/4 green Beast creature token.
//! Flashback {6}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 0f18695d6f0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Shadowbeast Sighting
static BEAST: CardDef = Token::BeastTokenG44.card();

pub static CARD: CardDef = Printed::ShadowbeastSighting
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BEAST, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&BEAST]);
